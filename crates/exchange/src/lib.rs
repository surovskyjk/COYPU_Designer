//! The exchange format of COYPU Designer, the design review and its reports.
//!
//! [`read_input`] parses and checks a document, [`evaluate`] calculates it and compares the results with the user's
//! limits, [`report::markdown`] writes the report, and [`compare`] tells which results are out of date. Nothing
//! here touches files or the network; text goes in and text comes out.
//!
//! The format is described in `docs/data-contracts/exchange.md`.

#![forbid(unsafe_code)]

// The parts of a design that the tests share name this crate from outside.
#[cfg(test)]
extern crate self as coypu_designer_exchange;
#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod test_parts;

mod calculate;
mod calculation;
mod compare;
pub mod document;
mod fingerprint;
mod input;
mod item;
mod measure;
pub mod report;
mod result;
pub mod schema;
mod sheet;
mod structure;
mod surfaces;
mod worked;

pub use calculate::{evaluate, evaluate_in, evaluate_work, Outcome};
pub use calculation::{
    file_sha256, from_input, read_calculation, CalculationFile, CalculationReference, ElementReference, Item,
};
pub use compare::{compare, ElementState, State};
pub use input::{
    format_of, read_input, Alignment, Application, Element, EntityId, Input, InputDocument, Limit, LimitKind,
    Project, Refusal, Source, Work,
};
pub use item::{CanHaveLimit, ItemOutcome, NumberedCheck, PartOutcome, ShownResult};
pub use result::{
    read_result, Calculation, Check, ElementResult, MethodUsed, Position, ResultDocument, ResultItem, Status,
    Summary,
};

pub use sheet::{sheets, CalculationSheet, ResultStep};
pub use surfaces::ShownSurfaces;
pub use worked::{
    examples, work_out_examples, Comparison, Example, Expected, Group, WorkedExample, WORKED_EXAMPLES,
};

/// `format` of an input document.
pub const INPUT_FORMAT: &str = "coypu-designer-input";
/// `format` of a result document.
pub const RESULT_FORMAT: &str = "coypu-designer-result";
/// `format` of the program's own file, `.coypud`.
pub const CALCULATION_FORMAT: &str = "coypu-designer-calculation";
/// The version of the three formats that this program reads and writes.
pub const FORMAT_VERSION: u64 = 1;
/// Printed in every result and report.
pub const NOTICE: &str = "These results must be checked by a qualified person before they are used. The program does \
                          not replace the judgement of an engineer or the standards that apply to the project.";
