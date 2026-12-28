//! The factor by which moving loads exceed resting ones.

use alloc::vec::Vec;

use crate::error::{InputError, ValidRange, OWN_BOUND};
use crate::formula::functions::{in_kmh, not_negative};
use crate::formula::{formulas, Law};
use crate::method::Method as MethodInfo;
use crate::trace::{Recorder, Traced};
use crate::units::Speed;

formulas! {
    /// Dynamic factor
    dynamic_factor: D = |
        t: f64 = "statistical certainty",
        phi: f64 = "condition of the track",
        V: Speed = "speed",
    | -> f64 { 1.0 + t * phi * (1.0 + not_negative(in_kmh(V) - 60.0) / 140.0) }
}

/// Eisenmann's dynamic factor.
pub const EISENMANN: MethodInfo = MethodInfo {
    id: "eisenmann",
    title: "Dynamic factor from speed and track condition (Eisenmann)",
    laws: &[Law::Formula(&dynamic_factor::FORMULA)],
    remark: "",
    source: "C. Esveld, Modern Railway Track, digital edition 4.1, section 5.6.2, eq. (5.59), and 5.8.3 for the \
             formation; A. Lau, Railway Engineering Compendium, chapter 1, railwayengineering.no",
    validity: "Speeds up to 200 km/h, φ from 0.1 (very good track) to 0.3 (bad track), t from 0 to 3. For t, Esveld \
               takes 3 for the rail and its supports, 2 for the ballast and 1 for the formation; the Compendium \
               takes 2 for the ground as well.",
};

/// A dynamic factor that the user gives.
pub const GIVEN: MethodInfo = MethodInfo {
    id: "given",
    title: "Dynamic factor given by the user",
    laws: &[],
    remark: "The factors are used as given, without unit.",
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
    reason: OWN_BOUND,
};

/// How the dynamic factors are found. The rail and the sleeper, the ballast, and the formation take a factor each:
/// a rail must be safe against rarer loads than a bed that yields slowly, and the neighbouring sleepers that load the
/// formation are not all struck at once (Esveld, section 5.8.3).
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
        /// `t` for the pressure between the sleeper and the ballast.
        certainty_ballast: f64,
        /// `t` for the pressure under the ballast.
        certainty_formation: f64,
    },
    /// See [`GIVEN`].
    Given {
        /// Factor for the rail and the sleeper.
        rail: f64,
        /// Factor for the pressure between the sleeper and the ballast.
        ballast: f64,
        /// Factor for the pressure under the ballast.
        formation: f64,
    },
}

/// The three factors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Factors<N = f64> {
    /// For the rail and the sleeper.
    pub rail: N,
    /// For the pressure between the sleeper and the ballast.
    pub ballast: N,
    /// For the pressure under the ballast.
    pub formation: N,
}

/// Symbol and meaning of a factor, and symbol and field of its certainty.
type Names = (&'static str, &'static str, &'static str, &'static str);

const RAIL: Names = (
    "D_r",
    "dynamic factor for the rail and the sleeper",
    "t_r",
    "dynamic.certainty_rail",
);
const BALLAST: Names = (
    "D_b",
    "dynamic factor for the pressure on the ballast",
    "t_b",
    "dynamic.certainty_ballast",
);
const FORMATION: Names = (
    "D_f",
    "dynamic factor for the pressure under the ballast",
    "t_f",
    "dynamic.certainty_formation",
);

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
                certainty_formation,
            } => {
                EISENMANN_SPEED.check("dynamic.speed", speed, errors);
                TRACK_CONDITION.check_si("dynamic.track_condition", track_condition, errors);
                CERTAINTY.check_si("dynamic.certainty_rail", certainty_rail, errors);
                CERTAINTY.check_si("dynamic.certainty_ballast", certainty_ballast, errors);
                CERTAINTY.check_si("dynamic.certainty_formation", certainty_formation, errors);
            }
            Self::Given {
                rail,
                ballast,
                formation,
            } => {
                GIVEN_FACTOR.check_si("dynamic.rail", rail, errors);
                GIVEN_FACTOR.check_si("dynamic.ballast", ballast, errors);
                GIVEN_FACTOR.check_si("dynamic.formation", formation, errors);
            }
        }
    }

    pub(crate) fn factors<R: Recorder>(&self, r: &mut R) -> Factors<Traced<f64>> {
        match *self {
            Self::Eisenmann {
                speed,
                track_condition,
                certainty_rail,
                certainty_ballast,
                certainty_formation,
            } => {
                let v = r.input("V", "speed", "dynamic.speed", speed);
                let phi = r.input(
                    "phi",
                    "condition of the track",
                    "dynamic.track_condition",
                    track_condition,
                );
                let mut factor = |certainty: f64, (name, meaning, symbol, field): Names| {
                    let t = r.input(symbol, "statistical certainty", field, certainty);
                    let factor = dynamic_factor::step(r, t, phi, v);
                    r.call(factor, name, meaning)
                };
                Factors {
                    rail: factor(certainty_rail, RAIL),
                    ballast: factor(certainty_ballast, BALLAST),
                    formation: factor(certainty_formation, FORMATION),
                }
            }
            Self::Given {
                rail,
                ballast,
                formation,
            } => Factors {
                rail: r.input(RAIL.0, RAIL.1, "dynamic.rail", rail),
                ballast: r.input(BALLAST.0, BALLAST.1, "dynamic.ballast", ballast),
                formation: r.input(FORMATION.0, FORMATION.1, "dynamic.formation", formation),
            },
        }
    }
}
