//! Examples with known results. The app and the command line calculate them, so that a user can see that all is well.

use coypu_designer_sheet::language::Language;
use coypu_designer_sheet::text;
use coypu_designer_sheet::value::{self, Digits};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::calculate::evaluate_work;
use crate::input::{strictly, Refusal, Work};
use crate::measure::RawMeasure;
use crate::report::with_plain_unit;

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
    /// The same as text.
    pub shown: ShownComparison,
}

/// A comparison as people read it, with the units and in the language of the reader.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ShownComparison {
    /// The value that must come out.
    pub expected: String,
    /// The value that came out, or a dash.
    pub calculated: String,
    /// The size of their difference, or a dash.
    pub difference: String,
    /// The greatest accepted difference.
    pub tolerance: String,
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
                let shown = |value, digits| {
                    let digits = text::write(&value::number(value, digits).in_language(language));
                    with_plain_unit(&digits, &expected.unit)
                };
                let or_dash = |text: Option<String>| text.unwrap_or_else(|| "–".to_owned());
                let shown = ShownComparison {
                    expected: shown(expected.value, Digits::AsGiven),
                    calculated: or_dash(calculated.map(|value| shown(value, Digits::Compared))),
                    difference: or_dash(difference.map(|share| language.number(&in_percent(share)))),
                    tolerance: language.number(&in_percent(expected.tolerance)),
                };
                Comparison {
                    result: expected.result.clone(),
                    label: item.map_or_else(|| expected.result.clone(), |item| item.label.clone()),
                    expected: expected.value,
                    calculated,
                    unit: expected.unit.clone(),
                    difference,
                    tolerance: expected.tolerance,
                    passed: difference.is_some_and(|difference| difference.abs() <= expected.tolerance),
                    shown,
                }
            })
            .collect();
        let translated =
            |text: &Option<Text>| text.as_ref().map(|text| text.in_language(language).to_owned());
        WorkedExample {
            id: self.id.clone(),
            group: self.group,
            title: self.title.in_language(language).to_owned(),
            hint: translated(&self.hint),
            source: self.source.clone(),
            note: translated(&self.note),
            chosen: self.chosen.clone(),
            item: self.item.clone(),
            passed: !comparisons.is_empty() && comparisons.iter().all(|comparison| comparison.passed),
            comparisons,
        }
    }
}
/// The size of a difference with two digits, such as `0.0077 %`. One too small to matter is not written out.
fn in_percent(share: f64) -> String {
    const SMALLEST: f64 = 1e-9;
    let percent = share.abs() * 100.0;
    if share == 0.0 {
        return "0 %".to_owned();
    }
    if share.abs() < SMALLEST {
        return "< 0.0000001 %".to_owned();
    }
    // The exponent after rounding to two digits; the standard library prints it the same way on every system.
    let exponent: i32 = format!("{percent:.1e}")
        .rsplit('e')
        .next()
        .and_then(|exponent| exponent.parse().ok())
        .unwrap_or(0);
    let decimals = usize::try_from((1 - exponent).max(0)).unwrap_or(0);
    let digits = format!("{percent:.decimals$}");
    let digits = match digits.contains('.') {
        true => digits.trim_end_matches('0').trim_end_matches('.'),
        false => &digits,
    };
    format!("{digits} %")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_difference_has_two_digits() {
        for (share, text) in [
            (0.0, "0 %"),
            (-1.4e-16, "< 0.0000001 %"),
            (1e-9, "0.0000001 %"),
            (-3.795e-7, "0.000038 %"),
            (0.00777, "0.78 %"),
            (0.002, "0.2 %"),
            (0.01, "1 %"),
            (0.999, "100 %"),
            (1.0, "100 %"),
        ] {
            assert_eq!(in_percent(share), text);
        }
    }
}
