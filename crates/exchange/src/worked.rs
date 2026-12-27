//! Examples with known results. The app and the command line calculate them, so that a user can see that all is well.

use coypu_designer_sheet::language::Language;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::calculate::evaluate_work;
use crate::input::{strictly, Refusal, Work};
use crate::measure::RawMeasure;

/// The examples as a file: input and expected results of each one.
pub const WORKED_EXAMPLES: &str = include_str!("worked-examples.json");

/// Where the expected results come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    /// Round numbers that are chosen here, so that a reader can work the example out by head.
    Easy,
    /// Printed in a public source.
    Published,
}

/// A text in every language of the app.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Text {
    en: String,
    cs: String,
    de: String,
}

impl Text {
    fn in_language(&self, language: Language) -> &str {
        match language {
            Language::English => &self.en,
            Language::Czech => &self.cs,
            Language::German => &self.de,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    examples: Vec<Example>,
}

/// An example with the results that must come out.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Example {
    /// Its name in this program.
    pub id: String,
    /// Where the expected results come from.
    pub group: Group,
    title: Text,
    /// How to work it out by head.
    hint: Option<Text>,
    /// The public source.
    pub source: Option<String>,
    /// What the source leaves open or rounds.
    note: Option<Text>,
    /// JSON pointers to inputs that the source does not give and that do not change the expected results.
    #[serde(default)]
    pub chosen: Vec<String>,
    /// What is calculated, as an element of the exchange format writes it.
    pub item: Value,
    /// The results that must come out.
    pub expected: Vec<Expected>,
}

/// A result that must come out.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expected {
    /// Its key.
    pub result: String,
    /// The value.
    pub value: f64,
    /// Its unit.
    pub unit: String,
    /// The greatest accepted difference, as a share of the value.
    pub tolerance: f64,
}

/// An example after it was calculated.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WorkedExample {
    /// Its name in this program.
    pub id: String,
    /// Where the expected results come from.
    pub group: Group,
    /// Its title.
    pub title: String,
    /// How to work it out by head.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    /// The public source, in its own language.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// What the source leaves open or rounds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// JSON pointers to inputs that the source does not give and that do not change the expected results.
    pub chosen: Vec<String>,
    /// What is calculated.
    pub item: Value,
    /// The comparisons.
    pub comparisons: Vec<Comparison>,
    /// Whether every result came out within its tolerance.
    pub passed: bool,
}

/// An expected result beside the calculated one.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Comparison {
    /// The key of the result.
    pub result: String,
    /// What it is.
    pub label: String,
    /// The value that must come out.
    pub expected: f64,
    /// The value that came out; none if the example was refused.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calculated: Option<f64>,
    /// The unit of both.
    pub unit: String,
    /// Their difference as a share of the expected value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub difference: Option<f64>,
    /// The greatest accepted difference.
    pub tolerance: f64,
    /// Whether the difference is accepted.
    pub passed: bool,
}

/// Reads the examples of this program.
///
/// # Errors
///
/// Where the file is wrong, which a test rules out.
pub fn examples() -> Result<Vec<Example>, Vec<Refusal>> {
    let file: File = strictly(&mut serde_json::Deserializer::from_str(WORKED_EXAMPLES))?;
    Ok(file.examples)
}

/// Calculates every example in the same way as a calculation of the user.
///
/// # Errors
///
/// As [`examples`]. An example that is refused has comparisons without a calculated value and has not passed.
pub fn work_out_examples(language: Language) -> Result<Vec<WorkedExample>, Vec<Refusal>> {
    Ok(examples()?
        .iter()
        .map(|example| example.work_out(language))
        .collect())
}

impl Example {
    /// Calculates the example.
    #[must_use]
    pub fn work_out(&self, language: Language) -> WorkedExample {
        let outcome = strictly::<Work, _>(&self.item).and_then(|work| evaluate_work(&work, language));
        let found: Vec<_> = outcome
            .into_iter()
            .flat_map(|outcome| outcome.calculations)
            .flat_map(|calculation| calculation.results)
            .collect();
        let comparisons: Vec<Comparison> = self
            .expected
            .iter()
            .map(|expected| {
                let item = found.iter().find(|item| item.key == expected.result);
                let calculated = item.and_then(|item| {
                    let value = RawMeasure {
                        value: item.value.value,
                        unit: item.value.unit.clone(),
                    };
                    value.express(&expected.unit)
                });
                let difference = calculated.map(|value| (value - expected.value) / expected.value);
                Comparison {
                    result: expected.result.clone(),
                    label: item.map_or_else(|| expected.result.clone(), |item| item.label.clone()),
                    expected: expected.value,
                    calculated,
                    unit: expected.unit.clone(),
                    difference,
                    tolerance: expected.tolerance,
                    passed: difference.is_some_and(|difference| difference.abs() <= expected.tolerance),
                }
            })
            .collect();
        let text = |text: &Option<Text>| text.as_ref().map(|text| text.in_language(language).to_owned());
        WorkedExample {
            id: self.id.clone(),
            group: self.group,
            title: self.title.in_language(language).to_owned(),
            hint: text(&self.hint),
            source: self.source.clone(),
            note: text(&self.note),
            chosen: self.chosen.clone(),
            item: self.item.clone(),
            passed: !comparisons.is_empty() && comparisons.iter().all(|comparison| comparison.passed),
            comparisons,
        }
    }
}
