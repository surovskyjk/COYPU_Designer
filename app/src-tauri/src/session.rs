//! The open calculation and its file. Nothing here opens a window, so that all of it can be tested.

use std::path::{Path, PathBuf};

use coypu_designer_exchange::document::{of_calculation, Form};
use coypu_designer_exchange::{
    evaluate, file_sha256, format_of, from_input, read_calculation, read_input, report, CalculationFile,
    CalculationReference, Refusal, Source, CALCULATION_FORMAT, INPUT_FORMAT,
};
use coypu_designer_files as files;
use coypu_designer_sheet::language::Language;
use serde::{Deserialize, Serialize};

use crate::failure::{Code, Failure};

/// The ending of a calculation file.
pub const ENDING: &str = "coypud";

/// The place of the open calculation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Session {
    /// Its file; none before the first save.
    saved: Option<Saved>,
}

/// A file as this program last read or wrote it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Saved {
    path: PathBuf,
    sha256: String,
}

/// A calculation on its way to the page. The page learns the name of the file, never its folder.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Opened {
    /// The calculation.
    pub calculation: CalculationFile,
    /// The name of its file; none before the first save.
    pub file_name: Option<String>,
}

/// What can be written beside the calculation itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Export {
    /// The calculation sheet as LaTeX.
    SheetLatex,
    /// The calculation sheet as Markdown.
    SheetMarkdown,
    /// The input document for other COYPU programs.
    Input,
    /// The result document for other COYPU programs.
    Result,
    /// The report of the design review.
    Report,
}

/// A document that is ready to be written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    /// Its text.
    pub text: String,
    /// Parts of the calculation that have no place in it, because they belong to no element of Builder.
    pub left_out: usize,
}

/// A new id for a calculation: a random UUID.
fn new_id() -> String {
    uuid::Uuid::new_v4().hyphenated().to_string()
}

fn name_of(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

impl Session {
    /// Starts a calculation with a new id.
    pub fn start(&mut self, name: String) -> Opened {
        self.saved = None;
        Opened {
            calculation: CalculationFile::new(new_id(), name),
            file_name: None,
        }
    }

    /// Opens a calculation file, or makes a new calculation of an input document. The open calculation stays when the
    /// file is refused.
    pub fn open(&mut self, path: &Path, language: Language) -> Result<Opened, Failure> {
        let name = name_of(path);
        let text = files::read(path).map_err(|error| Failure::file(Code::Read, &name, &error))?;
        let sha256 = file_sha256(text.as_bytes());
        match format_of(&text).as_deref() {
            Some(INPUT_FORMAT) => {
                let title = name.trim_end_matches(".json").trim_end_matches(".input.designer");
                let source = Source {
                    name: name.clone(),
                    sha256,
                };
                let calculation = from_input(&text, new_id(), title.to_owned(), Some(source))?;
                self.saved = None;
                Ok(Opened {
                    calculation,
                    file_name: None,
                })
            }
            Some(CALCULATION_FORMAT) => {
                let calculation = read_calculation(&text, language)?;
                self.saved = Some(Saved {
                    path: path.to_owned(),
                    sha256,
                });
                Ok(Opened {
                    calculation,
                    file_name: Some(name),
                })
            }
            _ => Err(Failure::new(Code::UnknownDocument, name)),
        }
    }

    /// The path of the open calculation.
    pub fn path(&self) -> Option<&Path> {
        self.saved.as_ref().map(|saved| saved.path.as_path())
    }

    /// Writes the calculation. In another file than before it is a separate calculation, so it gets a new id. A file
    /// that another program has changed is replaced only when `replace_changed` says that the user agreed.
    pub fn save(
        &mut self,
        mut calculation: CalculationFile,
        path: &Path,
        replace_changed: bool,
        language: Language,
    ) -> Result<Opened, Failure> {
        let name = name_of(path);
        let failed = |error| Failure::file(Code::Write, &name, &error);
        let same = |saved: &Saved| saved.path == path || files::is_same_file(&saved.path, path);
        if let Some(saved) = &self.saved {
            if !same(saved) {
                calculation.id = new_id();
            } else if !replace_changed {
                let now = files::read(path).map(|text| file_sha256(text.as_bytes()));
                // A file that is gone is written again; one that cannot be read as text was changed.
                let gone = now
                    .as_ref()
                    .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound);
                if !gone && now.ok().as_ref() != Some(&saved.sha256) {
                    return Err(Failure::new(Code::ChangedOnDisk, name));
                }
            }
        }
        let text = calculation.write()?;
        // What this program could not open again must not replace a good file.
        read_calculation(&text, language)?;
        files::write(path, &text, true).map_err(failed)?;
        self.saved = Some(Saved {
            path: path.to_owned(),
            sha256: file_sha256(text.as_bytes()),
        });
        Ok(Opened {
            calculation,
            file_name: Some(name),
        })
    }

    /// The file with its SHA-256, where it holds exactly this calculation.
    fn source(&self, calculation: &CalculationFile) -> Result<Option<Source>, Refusal> {
        let sha256 = file_sha256(calculation.write()?.as_bytes());
        let saved = self.saved.as_ref().filter(|saved| saved.sha256 == sha256);
        Ok(saved.map(|saved| Source {
            name: name_of(&saved.path),
            sha256,
        }))
    }

    /// Makes a document of the calculation.
    pub fn document(
        &self,
        calculation: &CalculationFile,
        export: Export,
        language: Language,
    ) -> Result<Document, Failure> {
        let saved = self.source(calculation)?;
        let sheet = |form| {
            let text = of_calculation(calculation, saved.as_ref(), form, language)?;
            Ok(Document { text, left_out: 0 })
        };
        match export {
            Export::SheetLatex => return sheet(Form::Latex),
            Export::SheetMarkdown => return sheet(Form::Markdown),
            Export::Input | Export::Result | Export::Report => {}
        }
        let (text, left_out) = calculation.to_input(language)?;
        let input = read_input(&text)?;
        let mut result = evaluate(&input)?;
        result.calculation = Some(CalculationReference {
            id: calculation.id.clone(),
            name: calculation.name.clone(),
            file_name: saved.as_ref().map(|source| source.name.clone()),
            file_sha256: saved.map(|source| source.sha256),
        });
        let text = match export {
            Export::Result => {
                serde_json::to_string_pretty(&result)
                    .map_err(|error| Failure::new(Code::Write, error.to_string()))?
                    + "\n"
            }
            Export::Report => report::markdown(&result),
            // A document that cannot be calculated never leaves the program.
            _ => text,
        };
        Ok(Document { text, left_out })
    }

    /// Writes an export to the place that the user chose.
    pub fn write_export(&self, path: &Path, document: &Document) -> Result<(), Failure> {
        let name = name_of(path);
        if self.path().is_some_and(|open| files::is_same_target(open, path)) {
            return Err(Failure::new(Code::IsOpen, name));
        }
        files::write(path, &document.text, true).map_err(|error| Failure::file(Code::Write, &name, &error))
    }
}

impl Export {
    /// The ending of the file's name, as `docs/data-contracts/exchange.md` recommends it.
    pub const fn ending(self) -> &'static str {
        match self {
            Self::SheetLatex => "tex",
            Self::SheetMarkdown => "sheet.md",
            Self::Input => "input.designer.json",
            Self::Result => "result.designer.json",
            Self::Report => "report.md",
        }
    }

    /// The ending that the system knows.
    pub const fn extension(self) -> &'static str {
        match self {
            Self::SheetLatex => "tex",
            Self::SheetMarkdown | Self::Report => "md",
            Self::Input | Self::Result => "json",
        }
    }
}

/// A file name for the name of a calculation that Windows and Linux both accept.
pub fn file_name(name: &str, ending: &str) -> String {
    let accepted = |c: char| match c {
        '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '-',
        c if c.is_control() => ' ',
        c => c,
    };
    let name: String = name.chars().map(accepted).take(100).collect();
    let name = name.trim_matches(|c: char| c == '.' || c.is_whitespace());
    // Windows takes these names for devices, whatever follows a dot.
    let stem = name.split('.').next().unwrap_or_default().to_ascii_uppercase();
    let device = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")));
    match name {
        "" => format!("calculation.{ending}"),
        name if device => format!("_{name}.{ending}"),
        name => format!("{name}.{ending}"),
    }
}

/// Adds the ending where the user left it out. The dialog has then asked about another name, so a file that is there
/// is not replaced.
pub fn with_ending(path: PathBuf, ending: &str) -> Result<PathBuf, Failure> {
    let wanted = format!(".{ending}").to_lowercase();
    if name_of(&path).to_lowercase().ends_with(&wanted) {
        return Ok(path);
    }
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(format!(".{ending}"));
    let path = path.with_file_name(name);
    if path.exists() {
        return Err(Failure::new(Code::Exists, name_of(&path)));
    }
    Ok(path)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use coypu_designer_exchange::Item;
    use serde_json::Value;

    use super::*;

    const ENGLISH: Language = Language::English;
    const EXAMPLE: &str = include_str!("../../../examples/track-section.coypud");
    const INPUT: &str = include_str!("../../../examples/track-section.input.json");

    /// A folder of one test, gone when the test is over.
    struct Folder(PathBuf);

    impl Folder {
        fn new() -> Self {
            let folder = std::env::temp_dir().join(format!("coypu-designer-app-{}", new_id()));
            std::fs::create_dir(&folder).unwrap();
            Self(folder)
        }

        fn with(&self, name: &str, text: &str) -> PathBuf {
            let path = self.0.join(name);
            std::fs::write(&path, text).unwrap();
            path
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn id_in(path: &Path) -> String {
        let text = std::fs::read_to_string(path).unwrap();
        read_calculation(&text, ENGLISH).unwrap().id
    }

    #[test]
    fn the_id_stays_with_the_file_and_a_copy_gets_its_own() {
        let folder = Folder::new();
        let mut session = Session::default();
        let started = session.start("Track 1".to_owned());
        assert_eq!(started.file_name, None);
        let id = started.calculation.id.clone();

        // The first file belongs to the calculation that was started.
        let first = folder.0.join("a.coypud");
        let saved = session.save(started.calculation, &first, false, ENGLISH).unwrap();
        assert_eq!(saved.file_name.as_deref(), Some("a.coypud"));
        assert_eq!((&saved.calculation.id, &id_in(&first)), (&id, &id));

        // It stays when the calculation changes.
        let mut changed = saved.calculation;
        changed.items.push(Item::default());
        let saved = session.save(changed, &first, false, ENGLISH).unwrap();
        assert_eq!(id_in(&first), id);

        // Another file is another calculation, and the first one is left alone.
        let second = folder.0.join("b.coypud");
        let copy = session.save(saved.calculation, &second, false, ENGLISH).unwrap();
        assert_ne!(copy.calculation.id, id);
        assert_eq!(id_in(&second), copy.calculation.id);
        assert_eq!(id_in(&first), id);
        assert_eq!(session.path(), Some(second.as_path()));
    }

    #[test]
    fn saving_an_unchanged_file_changes_no_byte() {
        let folder = Folder::new();
        let path = folder.with("a.coypud", EXAMPLE);
        let mut session = Session::default();
        let opened = session.open(&path, ENGLISH).unwrap();
        session.save(opened.calculation, &path, false, ENGLISH).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), EXAMPLE);
    }

    #[test]
    fn the_work_of_another_program_is_replaced_only_after_a_yes() {
        let folder = Folder::new();
        let path = folder.with("a.coypud", EXAMPLE);
        let mut session = Session::default();
        let opened = session.open(&path, ENGLISH).unwrap().calculation;
        let other = EXAMPLE.replace("Example line", "Changed elsewhere");
        assert_ne!(other, EXAMPLE);
        std::fs::write(&path, &other).unwrap();

        let refused = session.save(opened.clone(), &path, false, ENGLISH).unwrap_err();
        assert_eq!(
            refused,
            Failure::new(Code::ChangedOnDisk, "a.coypud"),
            "the message names the file, never its folder"
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), other);

        session.save(opened.clone(), &path, true, ENGLISH).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), EXAMPLE);

        // A file that is gone is simply written again.
        std::fs::remove_file(&path).unwrap();
        session.save(opened, &path, false, ENGLISH).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), EXAMPLE);
    }

    #[test]
    fn a_refused_file_leaves_the_open_calculation_open() {
        let folder = Folder::new();
        let good = folder.with("good.coypud", EXAMPLE);
        let mut session = Session::default();
        session.open(&good, ENGLISH).unwrap();
        let result = include_str!("../../../examples/track-section.result.json");
        for (name, text, code) in [
            ("text.coypud", "no JSON at all", Code::UnknownDocument),
            ("result.json", result, Code::UnknownDocument),
            (
                "newer.coypud",
                &EXAMPLE.replace("\"version\": 1", "\"version\": 2"),
                Code::Refused,
            ),
        ] {
            let path = folder.with(name, text);
            assert_eq!(session.open(&path, ENGLISH).unwrap_err().code, code, "{name}");
            assert_eq!(session.path(), Some(good.as_path()));
        }
        let missing = session.open(&folder.0.join("missing.coypud"), ENGLISH);
        let failure = missing.unwrap_err();
        assert_eq!(failure.code, Code::Read);
        assert!(failure.detail.starts_with("missing.coypud: "), "{failure:?}");
    }

    #[test]
    fn an_input_document_becomes_a_new_calculation() {
        let folder = Folder::new();
        let path = folder.with("line.input.designer.json", INPUT);
        let mut session = Session::default();
        let opened = session.open(&path, ENGLISH).unwrap();
        assert_eq!((opened.file_name, session.path()), (None, None));
        assert_eq!(opened.calculation.name, "line");
        let sources = opened.calculation.sources.clone();
        assert_eq!(sources[0].name, "line.input.designer.json");
        assert_eq!(sources[0].sha256, file_sha256(INPUT.as_bytes()));

        // What goes back to Builder has the same elements.
        let back = session
            .document(&opened.calculation, Export::Input, ENGLISH)
            .unwrap();
        let elements = |text: &str| serde_json::from_str::<Value>(text).unwrap()["elements"].clone();
        assert_eq!(elements(&back.text), elements(INPUT));
        assert_eq!(back.left_out, 0);
    }

    #[test]
    fn a_result_names_the_file_only_while_it_holds_the_same() {
        let folder = Folder::new();
        let path = folder.with("a.coypud", EXAMPLE);
        let mut session = Session::default();
        let mut calculation = session.open(&path, ENGLISH).unwrap().calculation;
        let reference = |session: &Session, calculation: &CalculationFile| {
            let document = session.document(calculation, Export::Result, ENGLISH).unwrap();
            serde_json::from_str::<Value>(&document.text).unwrap()["calculation"].clone()
        };
        let saved = reference(&session, &calculation);
        assert_eq!(saved["id"], calculation.id.as_str());
        assert_eq!(saved["file_name"], "a.coypud");
        assert_eq!(saved["file_sha256"], file_sha256(EXAMPLE.as_bytes()).as_str());

        calculation.name = "Another name".to_owned();
        let unsaved = reference(&session, &calculation);
        assert_eq!(unsaved["id"], calculation.id.as_str());
        assert_eq!(unsaved.get("file_sha256"), None);
        assert_eq!(unsaved.get("file_name"), None);
    }

    #[test]
    fn every_export_is_written_and_none_replaces_the_calculation() {
        let folder = Folder::new();
        let path = folder.with("a.coypud", EXAMPLE);
        let mut session = Session::default();
        let calculation = session.open(&path, ENGLISH).unwrap().calculation;
        for (export, begin) in [
            (Export::SheetLatex, "%"),
            (Export::SheetMarkdown, "# Calculation sheet"),
            (Export::Input, "{"),
            (Export::Result, "{"),
            (Export::Report, "# "),
        ] {
            let document = session.document(&calculation, export, ENGLISH).unwrap();
            assert!(document.text.starts_with(begin), "{export:?}");
            let refused = session.write_export(&path, &document).unwrap_err();
            assert_eq!(refused.code, Code::IsOpen);
            let place = folder.0.join(file_name("a", export.ending()));
            assert!(place
                .to_string_lossy()
                .ends_with(&format!(".{}", export.extension())));
            session.write_export(&place, &document).unwrap();
            assert_eq!(std::fs::read_to_string(&place).unwrap(), document.text);
        }
        assert_eq!(std::fs::read_to_string(&path).unwrap(), EXAMPLE);
    }

    #[test]
    fn a_calculation_without_builder_has_a_sheet_and_nothing_for_builder() {
        let mut session = Session::default();
        let example = coypu_designer_exchange::examples().unwrap().remove(0);
        let mut calculation = session.start("Alone".to_owned()).calculation;
        calculation.items = vec![serde_json::from_value(example.item).unwrap()];
        session
            .document(&calculation, Export::SheetLatex, ENGLISH)
            .unwrap();
        let refused = session.document(&calculation, Export::Result, ENGLISH);
        assert_eq!(refused.unwrap_err().code, Code::Refused);
    }

    #[test]
    fn names_of_files_work_on_every_system() {
        for (name, file) in [
            ("Track 1, open line", "Track 1, open line.coypud"),
            ("Kolej č. 1", "Kolej č. 1.coypud"),
            ("a/b\\c:d*e?", "a-b-c-d-e-.coypud"),
            ("../../etc/passwd", "-..-etc-passwd.coypud"),
            ("line\nbreak", "line break.coypud"),
            (" .. ", "calculation.coypud"),
            ("con", "_con.coypud"),
            ("LPT1.x", "_LPT1.x.coypud"),
            ("console", "console.coypud"),
        ] {
            assert_eq!(file_name(name, ENDING), file);
        }
        assert_eq!(file_name(&"a".repeat(300), ENDING).len(), 107);
    }

    #[test]
    fn a_missing_ending_is_added_but_never_replaces_a_file() {
        let folder = Folder::new();
        let there = folder.with("a.coypud", "");
        for named in ["a.coypud", "A.COYPUD"] {
            let path = folder.0.join(named);
            assert_eq!(with_ending(path.clone(), ENDING), Ok(path));
        }
        assert_eq!(
            with_ending(folder.0.join("b.v2"), ENDING),
            Ok(folder.0.join("b.v2.coypud"))
        );
        // The dialog asked about "a", which is another file.
        let refused = with_ending(folder.0.join("a"), ENDING).unwrap_err();
        assert_eq!(refused, Failure::new(Code::Exists, "a.coypud"));
        assert!(there.exists());
    }
}
