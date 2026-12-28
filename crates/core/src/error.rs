//! What a calculation says when it refuses its input.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::units::Quantity;

/// One reason why an input is refused.
#[derive(Clone, Debug, PartialEq)]
pub struct InputError {
    /// The field, as the exchange format names it, for example `layers_from_bottom[1].thickness`.
    pub field: String,
    /// What is wrong with it.
    pub problem: Problem,
}

/// The kinds of refusal.
#[derive(Clone, Debug, PartialEq)]
pub enum Problem {
    /// The value lies outside the validity range.
    OutOfRange {
        /// The value, in `unit`.
        value: f64,
        /// The unit of `value`, `min` and `max`.
        unit: &'static str,
        /// The least accepted value.
        min: f64,
        /// The greatest accepted value.
        max: f64,
        /// Where the range comes from.
        reason: &'static str,
    },
    /// Any other refusal.
    Invalid {
        /// The sentence, with `{}` in the place of each value, so that a program can translate it.
        text: &'static str,
        /// The values.
        values: Vec<String>,
    },
}

impl InputError {
    pub(crate) fn invalid(field: impl Into<String>, text: &'static str, values: &[String]) -> Self {
        Self {
            field: field.into(),
            problem: Problem::Invalid {
                text,
                values: values.to_vec(),
            },
        }
    }
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.problem {
            Problem::OutOfRange {
                value,
                unit,
                min,
                max,
                reason,
            } => {
                let space = if unit.is_empty() { "" } else { " " };
                write!(
                    f,
                    "{}: {value}{space}{unit} is outside the valid range {min} to {max}{space}{unit} ({reason})",
                    self.field
                )
            }
            Problem::Invalid { text, values } => {
                write!(f, "{}: ", self.field)?;
                let mut values = values.iter();
                for (i, part) in text.split("{}").enumerate() {
                    if i > 0 {
                        f.write_str(values.next().map_or("", String::as_str))?;
                    }
                    f.write_str(part)?;
                }
                Ok(())
            }
        }
    }
}

impl core::error::Error for InputError {}

/// The accepted range of one quantity, in the unit an engineer reads.
#[derive(Clone, Copy, Debug)]
pub struct ValidRange {
    /// The unit of `min` and `max`.
    pub unit: &'static str,
    /// How many SI units one `unit` is.
    pub si_per_unit: f64,
    /// The least accepted value.
    pub min: f64,
    /// The greatest accepted value.
    pub max: f64,
    /// Where the range comes from.
    pub reason: &'static str,
}

/// The reason of every range that no source gives. It catches slips such as a wrong unit and says nothing about
/// good design.
pub const OWN_BOUND: &str = "the program's own bound against slips, from no source";

/// Room for the rounding of a unit conversion, so that 200 mm is inside a range that ends at 0.2 m.
const ROUNDING: f64 = 1e-12;

impl ValidRange {
    pub(crate) fn check_si(&self, field: &str, si: f64, errors: &mut Vec<InputError>) {
        let value = si / self.si_per_unit;
        let slack = ROUNDING * self.min.abs().max(self.max.abs());
        // Written so that NaN fails.
        let inside = value >= self.min - slack && value <= self.max + slack;
        if !inside {
            errors.push(InputError {
                field: field.into(),
                problem: Problem::OutOfRange {
                    value,
                    unit: self.unit,
                    min: self.min,
                    max: self.max,
                    reason: self.reason,
                },
            });
        }
    }

    pub(crate) fn check<Q: Quantity>(&self, field: &str, quantity: Q, errors: &mut Vec<InputError>) {
        self.check_si(field, quantity.si(), errors);
    }
}

pub(crate) fn finish(errors: Vec<InputError>) -> Result<(), Vec<InputError>> {
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}
