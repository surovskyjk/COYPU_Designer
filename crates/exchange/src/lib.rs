//! The exchange format of COYPU Designer, the design review and its reports.
//!
//! [`read_input`] parses and checks a document, [`evaluate`] calculates it and compares the results with the user's
//! limits, [`report::markdown`] writes the report, and [`compare`] tells which results are out of date. Nothing
//! here touches files or the network; text goes in and text comes out.
//!
//! The format is described in `docs/data-contracts/exchange.md`.

#![forbid(unsafe_code)]

mod calculate;
mod compare;
mod fingerprint;
mod input;
mod measure;
pub mod report;
mod result;
pub mod schema;

pub use calculate::evaluate;
pub use compare::{compare, ElementState, State};
pub use input::{
    read_input, Alignment, Application, Element, EntityId, Input, InputDocument, Limit, LimitKind, Project,
    Refusal, Source,
};
pub use result::{
    read_result, Calculation, Check, ElementResult, MethodUsed, Position, ResultDocument, ResultItem, Status,
    Summary,
};

/// `format` of an input document.
pub const INPUT_FORMAT: &str = "coypu-designer-input";
/// `format` of a result document.
pub const RESULT_FORMAT: &str = "coypu-designer-result";
/// The version of both formats that this program reads and writes.
pub const FORMAT_VERSION: u64 = 1;
/// Printed in every result and report.
pub const NOTICE: &str = "These results must be checked by a qualified person before they are used. The program does \
                          not replace the judgement of an engineer or the standards that apply to the project.";
