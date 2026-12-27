//! The result document.

use coypu_designer_sheet::language::Language;
use serde::{Deserialize, Serialize};

use crate::calculation::CalculationReference;
use crate::input::{read, Alignment, Application, EntityId, LimitKind, Project, Refusal, Source};
use crate::RESULT_FORMAT;

/// The outcome of a review.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Every limit is kept.
    Passed,
    /// At least one limit is not kept.
    NotPassed,
    /// Every limit is kept, but some elements have none. Only for a document as a whole.
    PartlyChecked,
    /// There is no limit to compare with.
    NotChecked,
}

/// A value with its unit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValueWithUnit {
    /// The value.
    pub value: f64,
    /// The unit.
    pub unit: String,
}

/// Where a greatest value occurs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Position {
    /// Position along the rail in metres, from the origin of the wheels' positions.
    pub along_rail_m: f64,
}

/// One result.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResultItem {
    /// The permanent key, which a limit refers to.
    pub key: String,
    /// What it is, in English.
    pub label: String,
    /// The value.
    pub value: ValueWithUnit,
    /// Where it occurs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<Position>,
}

/// A method that was used, with what a reader needs to check it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MethodUsed {
    /// Its identifier in the input.
    pub id: String,
    /// Its name.
    pub title: String,
    /// The formula with units.
    pub formula: String,
    /// The public source.
    pub source: String,
    /// The validity range.
    pub validity: String,
}

/// One calculation of an element.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Calculation {
    /// `substructure`, `track` or `welded_rail`.
    #[serde(rename = "type")]
    pub kind: String,
    /// The methods.
    pub methods: Vec<MethodUsed>,
    /// The results.
    pub results: Vec<ResultItem>,
    /// What the reader should know about these results.
    pub notes: Vec<String>,
}

/// One result compared with one limit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    /// The key of the result.
    pub result: String,
    /// The allowed side.
    pub kind: LimitKind,
    /// The result, in the unit of the limit.
    pub value: f64,
    /// The limit.
    pub limit: f64,
    /// The unit of both.
    pub unit: String,
    /// The used share of the limit: 1 is all of it. Left out where a least value is asked of a result of zero.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub utilisation: Option<f64>,
    /// `passed` or `not_passed`.
    pub status: Status,
    /// Where the user has the limit from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The user's remark.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// A warning of the program about this comparison.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

/// The results of one element.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ElementResult {
    /// Builder's permanent id, as in the input.
    pub id: EntityId,
    /// The name, as in the input.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The place, as in the input.
    pub alignment: Alignment,
    /// Fingerprint of this element's input.
    pub input_fingerprint: String,
    /// The outcome for this element.
    pub status: Status,
    /// The calculations.
    pub calculations: Vec<Calculation>,
    /// The comparisons with the limits.
    pub checks: Vec<Check>,
    /// Keys of the results that have no limit.
    pub without_limit: Vec<String>,
}

/// The whole review in numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Summary {
    /// The outcome of the document.
    pub status: Status,
    /// Number of elements.
    pub elements: usize,
    /// Number of comparisons.
    pub checks: usize,
    /// How many of them are kept.
    pub passed: usize,
    /// How many are not.
    pub not_passed: usize,
}

/// A whole result document.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResultDocument {
    /// Always [`RESULT_FORMAT`].
    pub format: String,
    /// Always [`crate::FORMAT_VERSION`].
    pub version: u64,
    /// The program that calculated.
    pub application: Application,
    /// The files that the input was made from, as in the input.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<Source>,
    /// The calculation file that it was made with, for a program that links to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calculation: Option<CalculationReference>,
    /// Always [`crate::NOTICE`].
    pub notice: String,
    /// The project, as in the input.
    pub project: Project,
    /// Fingerprint of the whole input.
    pub input_fingerprint: String,
    /// The review in numbers.
    pub summary: Summary,
    /// The elements, in the order of the input.
    pub elements: Vec<ElementResult>,
}

/// Parses a result document strictly.
///
/// # Errors
///
/// The reason why the document is refused.
pub fn read_result(text: &str) -> Result<ResultDocument, Vec<Refusal>> {
    read::<ResultDocument>(text, RESULT_FORMAT, Language::English).map(|(_, document)| document)
}
