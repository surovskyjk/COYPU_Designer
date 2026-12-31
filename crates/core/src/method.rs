//! What a calculation method states about itself. The report prints it beside the results.

use crate::error::ValidRange;
use crate::formula::Law;

/// The description of one method: enough for a reader to check it against its source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Method {
    /// The identifier in the exchange format.
    pub id: &'static str,
    /// The method's name.
    pub title: &'static str,
    /// The formulas, sums and searches of the method, in the order of the calculation.
    pub laws: &'static [Law],
    /// What the formulas alone do not say.
    pub remark: &'static str,
    /// The public source.
    pub source: &'static str,
    /// Where the method holds; input outside is refused where it can be recognised.
    pub validity: &'static str,
}

/// The methods of each calculation, by its name in the exchange format. An identifier is unique within one calculation only:
/// `given` is a dynamic factor in one and a neutral temperature in another.
pub const BY_CALCULATION: [(&str, &[&Method]); 3] = [
    (
        "substructure",
        &[
            &crate::substructure::ODEMARK,
            &crate::substructure::IVANOV,
            &crate::substructure::LAYERED_ELASTIC,
        ],
    ),
    (
        "track",
        &[
            &crate::track::ZIMMERMANN,
            &crate::dynamic::EISENMANN,
            &crate::dynamic::GIVEN,
            &crate::under_ballast::LOAD_SPREAD,
            &crate::under_ballast::BOUSSINESQ,
        ],
    ),
    (
        "welded_rail",
        &[
            &crate::welded_rail::THERMAL_FORCE,
            &crate::welded_rail::NEUTRAL_GIVEN,
            &crate::welded_rail::NEUTRAL_TENSIONING,
            &crate::welded_rail::CONSTANT_RESISTANCE,
            &crate::welded_rail::ELASTIC_PLASTIC_RESISTANCE,
        ],
    ),
];

/// Every method of this crate.
pub fn all() -> impl Iterator<Item = &'static Method> {
    BY_CALCULATION
        .into_iter()
        .flat_map(|(_, methods)| methods.iter().copied())
}

/// Every numeric validity range with the name of its field.
#[must_use]
pub const fn ranges() -> [(&'static str, &'static ValidRange); 31] {
    use crate::{dynamic, substructure, track, under_ballast, welded_rail};
    [
        ("modulus of the subgrade", &substructure::SUBGRADE_MODULUS),
        ("modulus of a layer", &substructure::LAYER_MODULUS),
        ("thickness of a layer", &substructure::LAYER_THICKNESS),
        ("diameter of the load plate", &substructure::PLATE_DIAMETER),
        ("Poisson's ratio", &substructure::POISSON_RATIO),
        ("correction factor of odemark", &substructure::CORRECTION_FACTOR),
        ("modulus of elasticity of the rail", &track::RAIL_ELASTICITY),
        ("second moment of area of the rail", &track::RAIL_SECOND_MOMENT),
        ("section modulus of the rail", &track::RAIL_SECTION_MODULUS),
        ("sleeper spacing", &track::SLEEPER_SPACING),
        ("track modulus for one rail", &track::TRACK_MODULUS),
        ("wheel load", &track::WHEEL_LOAD),
        ("position of a wheel", &track::WHEEL_POSITION),
        ("width of the sleeper's underside", &track::CONTACT_WIDTH),
        ("length of the loaded area under one rail", &track::CONTACT_LENGTH),
        ("distance of the rails", &track::RAIL_DISTANCE),
        ("ballast thickness", &under_ballast::BALLAST_THICKNESS),
        ("angle of load_spread", &under_ballast::SPREAD_ANGLE),
        ("speed for eisenmann", &dynamic::EISENMANN_SPEED),
        ("track condition for eisenmann", &dynamic::TRACK_CONDITION),
        ("certainty for eisenmann", &dynamic::CERTAINTY),
        ("given dynamic factor", &dynamic::GIVEN_FACTOR),
        ("cross-section of the rail", &welded_rail::RAIL_AREA),
        ("thermal expansion of the rail", &welded_rail::EXPANSION),
        ("rail temperature", &welded_rail::RAIL_TEMPERATURE),
        ("neutral temperature", &welded_rail::NEUTRAL_TEMPERATURE),
        ("longitudinal resistance for one rail", &welded_rail::RESISTANCE),
        (
            "displacement where sliding begins",
            &welded_rail::ELASTIC_DISPLACEMENT,
        ),
        ("length of the welded rail", &welded_rail::RAIL_LENGTH),
        ("freed length, tensioning", &welded_rail::FREED_LENGTH),
        ("extension, tensioning", &welded_rail::EXTENSION),
    ]
}
