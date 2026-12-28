//! Why a command did not do what the user asked for.

use std::io;

use coypu_designer_exchange::Refusal;
use serde::Serialize;

/// The page has a sentence for each code in every language.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Failure {
    /// The kind.
    pub code: Code,
    /// The name of the file, or what the system says.
    pub detail: String,
    /// Every reason, where a document is refused.
    pub refusals: Vec<Refusal>,
}

/// The kinds of failures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Code {
    /// A document or a calculation is refused.
    Refused,
    /// A file is neither a calculation nor an input document.
    UnknownDocument,
    /// A file cannot be read.
    Read,
    /// A file cannot be written.
    Write,
    /// Another program has changed the file since it was opened or saved.
    ChangedOnDisk,
    /// A file of the completed name exists, and the dialog did not ask about it.
    Exists,
    /// An export would replace the open calculation.
    IsOpen,
    /// A file dialog cannot be shown.
    Dialog,
}

impl Failure {
    /// A failure without refusals.
    pub fn new(code: Code, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
            refusals: Vec::new(),
        }
    }

    /// A file that cannot be read or written.
    pub fn file(code: Code, name: &str, error: &io::Error) -> Self {
        Self::new(code, format!("{name}: {error}"))
    }
}

impl From<Vec<Refusal>> for Failure {
    fn from(refusals: Vec<Refusal>) -> Self {
        Self {
            refusals,
            ..Self::new(Code::Refused, "")
        }
    }
}

impl From<Refusal> for Failure {
    fn from(refusal: Refusal) -> Self {
        Vec::from([refusal]).into()
    }
}
