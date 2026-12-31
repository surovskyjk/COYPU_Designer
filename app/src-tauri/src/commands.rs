//! What the page can ask for. `build.rs` and `capabilities/default.json` list the same names.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use coypu_designer_core::method::{Method, BY_CALCULATION};
use coypu_designer_exchange::{work_out_examples, CalculationFile, Item, ItemOutcome, WorkedExample};
use coypu_designer_sheet::language::Language;
use coypu_designer_sheet::methods::{describe, Described};
use serde::Serialize;
use tauri::{State, WebviewWindow};

use crate::dialog;
use crate::failure::{Code, Failure};
use crate::session::{file_name, with_ending, Export, Opened, Session, ENDING};
use crate::settings::{self, Settings};

/// What the commands share.
pub struct Shared {
    session: Mutex<Session>,
    /// Whether the page holds work that is not in a file.
    changed: AtomicBool,
    /// The file that the program was started with, until the page has asked for it.
    first_file: Mutex<Option<PathBuf>>,
    settings_file: Option<PathBuf>,
}

impl Shared {
    /// At the start of the program.
    pub fn new(settings_file: Option<PathBuf>, first_file: Option<PathBuf>) -> Self {
        Self {
            session: Mutex::default(),
            changed: AtomicBool::new(false),
            first_file: Mutex::new(first_file),
            settings_file,
        }
    }

    /// Whether the window can close without asking.
    pub fn may_close(&self) -> bool {
        !self.changed.load(Ordering::Relaxed)
    }

    fn session(&self) -> MutexGuard<'_, Session> {
        // A command that failed half-way has not changed the session: it is replaced whole.
        self.session.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// What the page needs first.
#[derive(Serialize)]
pub struct Start {
    version: &'static str,
    settings: Settings,
    /// The calculation that the program was started with.
    opened: Option<Opened>,
    /// Why that calculation cannot be opened.
    failure: Option<Failure>,
}

#[tauri::command]
pub fn start(shared: State<'_, Shared>) -> Start {
    let settings = settings::read(shared.settings_file.as_deref());
    let mut first = shared.first_file.lock().unwrap_or_else(PoisonError::into_inner);
    let language = settings.language.unwrap_or_default();
    let opened = first
        .take()
        .map(|path| shared.session().open(&path, language))
        .transpose();
    let (opened, failure) = match opened {
        Ok(opened) => (opened, None),
        Err(failure) => (None, Some(failure)),
    };
    Start {
        version: env!("CARGO_PKG_VERSION"),
        settings,
        opened,
        failure,
    }
}

#[tauri::command]
pub fn save_settings(
    window: WebviewWindow,
    shared: State<'_, Shared>,
    settings: Settings,
) -> Result<(), Failure> {
    // The page has its colours from the setting; a frame that stays as it was is no reason to refuse it.
    window.set_theme(settings.theme.of_window()).ok();
    let Some(file) = &shared.settings_file else {
        return Ok(());
    };
    settings::write(file, settings).map_err(|error| Failure::file(Code::Write, "settings.json", &error))
}

#[tauri::command]
pub fn new_calculation(shared: State<'_, Shared>, name: String) -> Opened {
    shared.session().start(name)
}

/// None if the user changed their mind.
#[tauri::command]
pub async fn open_calculation(
    window: WebviewWindow,
    shared: State<'_, Shared>,
    language: Language,
) -> Result<Option<Opened>, Failure> {
    let filter = ("COYPU", &[ENDING, "json"][..]);
    let Some(path) = dialog::open(&window, filter).await? else {
        return Ok(None);
    };
    shared.session().open(&path, language).map(Some)
}

/// Saves the calculation in its file, or asks for a place. None if the user changed their mind.
#[tauri::command]
pub async fn save_calculation(
    window: WebviewWindow,
    shared: State<'_, Shared>,
    calculation: CalculationFile,
    elsewhere: bool,
    replace_changed: bool,
    language: Language,
) -> Result<Option<Opened>, Failure> {
    let known = shared.session().path().map(ToOwned::to_owned);
    let path = match known.filter(|_| !elsewhere) {
        Some(path) => path,
        None => {
            let name = file_name(&calculation.name, ENDING);
            let filter = ("COYPU Designer", &[ENDING][..]);
            match dialog::save(&window, filter, &name).await? {
                Some(path) => with_ending(path, ENDING)?,
                None => return Ok(None),
            }
        }
    };
    let saved = shared
        .session()
        .save(calculation, &path, replace_changed, language)?;
    shared.changed.store(false, Ordering::Relaxed);
    Ok(Some(saved))
}

#[tauri::command]
pub fn set_changed(shared: State<'_, Shared>, changed: bool) {
    shared.changed.store(changed, Ordering::Relaxed);
}

/// Closes the window; the user has decided about the unsaved work.
#[tauri::command]
pub fn close_window(window: WebviewWindow) -> Result<(), Failure> {
    window
        .destroy()
        .map_err(|error| Failure::new(Code::Dialog, error.to_string()))
}

#[tauri::command(async)]
pub fn evaluate_item(item: Item, language: Language) -> ItemOutcome {
    item.evaluate(language)
}

/// Every item without its steps, which the overview does not show.
#[tauri::command(async)]
pub fn review(items: Vec<Item>, language: Language) -> Vec<ItemOutcome> {
    let outcomes = items.iter().map(|item| {
        let mut outcome = item.evaluate(language);
        for part in &mut outcome.parts {
            part.sheet = None;
        }
        outcome
    });
    outcomes.collect()
}

/// A method with the calculation that it belongs to.
#[derive(Serialize)]
pub struct Listed {
    part: &'static str,
    #[serde(flatten)]
    method: Described,
}

#[tauri::command(async)]
pub fn methods(language: Language) -> Vec<Listed> {
    let list = |(part, methods): (&'static str, &'static [&'static Method])| {
        methods.iter().map(move |method| Listed {
            part,
            method: describe(method, language),
        })
    };
    BY_CALCULATION.into_iter().flat_map(list).collect()
}

#[tauri::command(async)]
pub fn examples(language: Language) -> Result<Vec<WorkedExample>, Failure> {
    Ok(work_out_examples(language)?)
}

/// What was written.
#[derive(Serialize)]
pub struct Exported {
    file_name: String,
    left_out: usize,
}

/// Writes a document beside the calculation. None if the user changed their mind.
#[tauri::command]
pub async fn export(
    window: WebviewWindow,
    shared: State<'_, Shared>,
    calculation: CalculationFile,
    kind: Export,
    language: Language,
) -> Result<Option<Exported>, Failure> {
    let document = shared.session().document(&calculation, kind, language)?;
    let extension = kind.extension();
    let name = file_name(&calculation.name, kind.ending());
    let filter = (extension, &[extension][..]);
    let Some(path) = dialog::save(&window, filter, &name).await? else {
        return Ok(None);
    };
    let path = with_ending(path, extension)?;
    shared.session().write_export(&path, &document)?;
    Ok(Some(Exported {
        file_name: path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
        left_out: document.left_out,
    }))
}
