//! The file dialogs of the system.

use std::path::PathBuf;

use tauri::WebviewWindow;

use crate::failure::{Code, Failure};

#[cfg(all(feature = "scripted-dialogs", not(debug_assertions)))]
compile_error!("scripted-dialogs is for tests: a released app asks its user where a file goes");

/// A kind of files: its name for the user and its endings.
pub type Filter<'a> = (&'a str, &'a [&'a str]);

/// Asks for a file to open; none if the user changed their mind.
pub async fn open(window: &WebviewWindow, filter: Filter<'_>) -> Result<Option<PathBuf>, Failure> {
    #[cfg(feature = "scripted-dialogs")]
    if let Some(answer) = scripted::answer(None) {
        return Ok(answer);
    }
    let dialog = rfd::AsyncFileDialog::new().add_filter(filter.0, filter.1);
    shown(window, dialog, rfd::AsyncFileDialog::pick_file).await
}

/// Asks for a place to write to. The dialog itself asks before a file is replaced.
pub async fn save(
    window: &WebviewWindow,
    filter: Filter<'_>,
    name: &str,
) -> Result<Option<PathBuf>, Failure> {
    #[cfg(feature = "scripted-dialogs")]
    if let Some(answer) = scripted::answer(Some(name)) {
        return Ok(answer);
    }
    let dialog = rfd::AsyncFileDialog::new()
        .add_filter(filter.0, filter.1)
        .set_file_name(name);
    shown(window, dialog, rfd::AsyncFileDialog::save_file).await
}

/// Opens a dialog on the main thread, as the systems demand, and waits for the answer elsewhere.
async fn shown<F>(
    window: &WebviewWindow,
    dialog: rfd::AsyncFileDialog,
    show: impl FnOnce(rfd::AsyncFileDialog) -> F + Send + 'static,
) -> Result<Option<PathBuf>, Failure>
where
    F: std::future::Future<Output = Option<rfd::FileHandle>> + Send + 'static,
{
    let failed = |error: &dyn std::fmt::Display| Failure::new(Code::Dialog, error.to_string());
    let (answer, answered) = std::sync::mpsc::sync_channel(1);
    let dialog = dialog.set_parent(window);
    window
        .run_on_main_thread(move || {
            let shown = show(dialog);
            tauri::async_runtime::spawn(async move {
                // Nobody waits any more when the window was closed meanwhile.
                let _ = answer.send(shown.await);
            });
        })
        .map_err(|error| failed(&error))?;
    let waited = tauri::async_runtime::spawn_blocking(move || answered.recv()).await;
    let answer = waited
        .map_err(|error| failed(&error))?
        .map_err(|error| failed(&error))?;
    Ok(answer.map(|file| file.path().to_owned()))
}

#[cfg(feature = "scripted-dialogs")]
mod scripted {
    use std::path::PathBuf;

    /// The answer is the first line of the file that `COYPU_DESIGNER_ANSWERS` names, and the line is taken away. An
    /// answer that ends with a slash is a folder for the suggested name; an empty one is a user who changed their mind.
    /// Without the variable the dialog is asked.
    pub fn answer(name: Option<&str>) -> Option<Option<PathBuf>> {
        let file = std::env::var_os("COYPU_DESIGNER_ANSWERS")?;
        let text = std::fs::read_to_string(&file).ok()?;
        let (answer, rest) = text.split_once('\n').unwrap_or((&text, ""));
        std::fs::write(&file, rest).ok()?;
        let path = PathBuf::from(answer);
        Some(match name {
            _ if answer.is_empty() => None,
            Some(name) if answer.ends_with('/') => Some(path.join(name)),
            _ => Some(path),
        })
    }
}
