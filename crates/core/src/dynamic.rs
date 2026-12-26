//! The factor by which moving loads exceed resting ones.

use alloc::vec::Vec;

use crate::error::{InputError, ValidRange};
use crate::method::Method as MethodInfo;
use crate::units::{Quantity, Speed};

/// Eisenmann's dynamic factor.
pub const EISENMANN: MethodInfo = MethodInfo {
    id: "eisenmann",
    title: "Dynamic factor from speed and track condition (Eisenmann)",
    formula:
        "1 + t·φ for V < 60 km/h; 1 + t·φ·[1 + (V − 60)/140] for 60 ≤ V ≤ 200 km/h, with V in km/h, φ for \
              the condition of the track and t for the statistical certainty, both without unit.",
    source: "J. Eisenmann (1972), Germans gain a better understanding of track structure, Railway Gazette \
             International 128(8); restated in the Railway Engineering Compendium, chapter 1, \
             railwayengineering.no",
    validity: "Speeds up to 200 km/h, φ from 0.1 (very good track) to 0.3 (poor track), t from 0 to 3.",
};

/// A dynamic factor that the user gives.
pub const GIVEN: MethodInfo = MethodInfo {
    id: "given",
    title: "Dynamic factor given by the user",
    formula: "The factors are used as given, without unit.",
    source: "The user's input",
    validity: "Factors from 1 to 5.",
};

/// Accepted speed for Eisenmann's factor.
pub const EISENMANN_SPEED: ValidRange = ValidRange {
    unit: "km/h",
    si_per_unit: 1.0 / 3.6,
    min: 0.0,
    max: 200.0,
    reason: "range of the source",
};
/// Accepted track condition `φ`.
pub const TRACK_CONDITION: ValidRange = ValidRange {
    unit: "",
    si_per_unit: 1.0,
    min: 0.1,
    max: 0.3,
    reason: "range of the source",
};
/// Accepted certainty factor `t`.
pub const CERTAINTY: ValidRange = ValidRange {
    unit: "",
    si_per_unit: 1.0,
    min: 0.0,
    max: 3.0,
    reason: "range of the source",
};
/// Accepted factor of the user.
pub const GIVEN_FACTOR: ValidRange = ValidRange {
    unit: "",
    si_per_unit: 1.0,
    min: 1.0,
    max: 5.0,
    reason: "plausible for running trains",
};

/// How the dynamic factors are found. The rail and the sleeper take one factor, the ballast another, because a
/// rail must be safe against rarer loads than a bed that yields slowly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dynamic {
    /// See [`EISENMANN`].
    Eisenmann {
        /// Speed of the train.
        speed: Speed,
        /// `φ`.
        track_condition: f64,
        /// `t` for the rail and the sleeper.
        certainty_rail: f64,
        /// `t` for the ballast and what lies below it.
        certainty_ballast: f64,
    },
    /// See [`GIVEN`].
    Given {
        /// Factor for the rail and the sleeper.
        rail: f64,
        /// Factor for the ballast and what lies below it.
        ballast: f64,
    },
}

/// The two factors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Factors {
    /// For the rail and the sleeper.
    pub rail: f64,
    /// For the ballast and what lies below it.
    pub ballast: f64,
}

impl Dynamic {
    /// The description of the method.
    #[must_use]
    pub const fn info(&self) -> &'static MethodInfo {
        match self {
            Self::Eisenmann { .. } => &EISENMANN,
            Self::Given { .. } => &GIVEN,
        }
    }

    pub(crate) fn check(&self, errors: &mut Vec<InputError>) {
        match *self {
            Self::Eisenmann {
                speed,
                track_condition,
                certainty_rail,
                certainty_ballast,
            } => {
                EISENMANN_SPEED.check("dynamic.speed", speed, errors);
                TRACK_CONDITION.check_si("dynamic.track_condition", track_condition, errors);
                CERTAINTY.check_si("dynamic.certainty_rail", certainty_rail, errors);
                CERTAINTY.check_si("dynamic.certainty_ballast", certainty_ballast, errors);
            }
            Self::Given { rail, ballast } => {
                GIVEN_FACTOR.check_si("dynamic.rail", rail, errors);
                GIVEN_FACTOR.check_si("dynamic.ballast", ballast, errors);
            }
        }
    }

    pub(crate) fn factors(&self) -> Factors {
        match *self {
            Self::Eisenmann {
                speed,
                track_condition,
                certainty_rail,
                certainty_ballast,
            } => {
                let kmh = speed.si() * 3.6;
                let growth = 1.0 + (kmh - 60.0).max(0.0) / 140.0;
                let factor = |t: f64| 1.0 + t * track_condition * growth;
                Factors {
                    rail: factor(certainty_rail),
                    ballast: factor(certainty_ballast),
                }
            }
            Self::Given { rail, ballast } => Factors { rail, ballast },
        }
    }
}
