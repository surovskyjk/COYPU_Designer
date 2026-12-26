//! The rail as a beam on an elastic foundation under several wheels: deflection, bending stress, load of the
//! sleeper, and pressures under the sleeper and under the ballast.

use alloc::format;
use alloc::vec::Vec;

use crate::dynamic::{Dynamic, Factors};
use crate::error::{finish, InputError, ValidRange, OWN_BOUND};
use crate::method::Method as MethodInfo;
use crate::numeric::{greatest, Extreme};
use crate::under_ballast::{self, Geometry};
use crate::units::{
    BeddingModulus, Force, Length, Moment, Pressure, Quantity, SecondMoment, SectionModulus, Stiffness,
    TrackModulus,
};

/// The beam on an elastic foundation.
pub const ZIMMERMANN: MethodInfo = MethodInfo {
    id: "zimmermann",
    title: "Infinite beam on an elastic foundation (Winkler, Zimmermann)",
    formula: "Λ = (4EI/k)^(1/4); with ξ = |x|/Λ, η = e^(−ξ)(cos ξ + sin ξ) and μ = e^(−ξ)(cos ξ − sin ξ), summed over \
              the wheels Q: deflection w = Σ Q·η/(2kΛ), bending moment M = Σ Q·Λ·μ/4, sleeper load per rail \
              S = k·a·w, rail stress σ = M/W, contact pressure S/(b·l). The track modulus is k as given, or c/a \
              from the stiffness c of one support, or C·b·l/a from the bedding modulus C. Units: E in Pa; I in m⁴; \
              W in m³; k in N/m²; c in N/m; C in N/m³; Q, S in N; M in N·m; Λ, a, b, l, x, w in m.",
    source: "C. Esveld, Modern Railway Track, digital edition 4.1, sections 5.2, 5.3 and 5.8.2 (eq. 5.10, 5.17 to 5.28, \
             5.43, 5.76, 5.80), which names Winkler and Zimmermann; the same beam in D. Li et al. (2016), Railway \
             Geotechnics, eq. (4.1) to (4.10)",
    validity: "Linear and evenly spread support, sleeper spacing up to 1.0·Λ (the program's own bound). Shear deformation, the track's own \
               weight, lateral forces and thermal stress are left out. Negative support reactions are kept in the \
               sum; the report gives the greatest uplift.",
};

/// Accepted modulus of elasticity of rail steel.
pub const RAIL_ELASTICITY: ValidRange = ValidRange {
    unit: "GPa",
    si_per_unit: 1e9,
    min: 190.0,
    max: 220.0,
    reason: OWN_BOUND,
};
/// Accepted second moment of area of the rail.
pub const RAIL_SECOND_MOMENT: ValidRange = ValidRange {
    unit: "cm⁴",
    si_per_unit: 1e-8,
    min: 100.0,
    max: 10_000.0,
    reason: OWN_BOUND,
};
/// Accepted section modulus of the rail.
pub const RAIL_SECTION_MODULUS: ValidRange = ValidRange {
    unit: "cm³",
    si_per_unit: 1e-6,
    min: 20.0,
    max: 1000.0,
    reason: OWN_BOUND,
};
/// Accepted sleeper spacing.
pub const SLEEPER_SPACING: ValidRange = ValidRange {
    unit: "m",
    si_per_unit: 1.0,
    min: 0.4,
    max: 1.2,
    reason: OWN_BOUND,
};
/// Accepted track modulus for one rail.
pub const TRACK_MODULUS: ValidRange = ValidRange {
    unit: "MN/m²",
    si_per_unit: 1e6,
    min: 1.0,
    max: 500.0,
    reason: OWN_BOUND,
};
/// Accepted wheel load.
pub const WHEEL_LOAD: ValidRange = ValidRange {
    unit: "kN",
    si_per_unit: 1e3,
    min: 1.0,
    max: 250.0,
    reason: OWN_BOUND,
};
/// Accepted position of a wheel.
pub const WHEEL_POSITION: ValidRange = ValidRange {
    unit: "m",
    si_per_unit: 1.0,
    min: -1000.0,
    max: 1000.0,
    reason: OWN_BOUND,
};
/// Accepted width of the sleeper's underside.
pub const CONTACT_WIDTH: ValidRange = ValidRange {
    unit: "m",
    si_per_unit: 1.0,
    min: 0.1,
    max: 0.6,
    reason: OWN_BOUND,
};
/// Accepted length of the loaded area under one rail.
pub const CONTACT_LENGTH: ValidRange = ValidRange {
    unit: "m",
    si_per_unit: 1.0,
    min: 0.2,
    max: 1.5,
    reason: OWN_BOUND,
};
/// Accepted distance between the middles of the two rails.
pub const RAIL_DISTANCE: ValidRange = ValidRange {
    unit: "m",
    si_per_unit: 1.0,
    min: 0.6,
    max: 1.8,
    reason: OWN_BOUND,
};
/// Greatest number of wheels on one rail.
pub const MAX_WHEELS: usize = 200;
/// Greatest sleeper spacing over the characteristic length.
pub const MAX_SPACING_RATIO: f64 = 1.0;

/// The rail.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rail {
    /// Modulus of elasticity.
    pub elasticity: Pressure,
    /// Second moment of area about the horizontal axis.
    pub second_moment: SecondMoment,
    /// Section modulus of the foot.
    pub section_modulus_foot: SectionModulus,
    /// Section modulus of the head, when its stress is wanted.
    pub section_modulus_head: Option<SectionModulus>,
}

/// How the elasticity of the track is given.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Foundation {
    /// Track modulus for one rail.
    TrackModulus(TrackModulus),
    /// Stiffness of one support of one rail.
    SupportStiffness(Stiffness),
    /// Bedding modulus under the sleeper.
    BeddingModulus(BeddingModulus),
}

/// A wheel on the rail.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wheel {
    /// Position along the rail, from any origin.
    pub position: Length,
    /// Static load of the wheel, for one rail.
    pub load: Force,
}

/// The input.
#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    /// The rail.
    pub rail: Rail,
    /// Distance of the sleepers' middles.
    pub sleeper_spacing: Length,
    /// Width of the sleeper's underside, along the track.
    pub contact_width: Length,
    /// Length of the loaded area under one rail, across the track.
    pub contact_length: Length,
    /// Distance between the middles of the two rails.
    pub rail_distance: Length,
    /// Elasticity of the track.
    pub foundation: Foundation,
    /// Thickness of the ballast under the sleeper.
    pub ballast_thickness: Length,
    /// Method for the pressure under the ballast.
    pub under_ballast: under_ballast::Method,
    /// The wheels on one rail.
    pub wheels: Vec<Wheel>,
    /// The dynamic factors.
    pub dynamic: Dynamic,
}

/// A greatest value and its place, measured like the positions of the wheels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct At<Q> {
    /// The greatest value.
    pub value: Q,
    /// Its place.
    pub position: Length,
}

/// The results. All but the first two hold the dynamic factor, and all are magnitudes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackResult {
    /// Characteristic length `Λ`.
    pub characteristic_length: Length,
    /// Track modulus for one rail.
    pub track_modulus: TrackModulus,
    /// The dynamic factors.
    pub factors: Factors,
    /// Greatest deflection of the rail.
    pub deflection: At<Length>,
    /// Greatest uplift of the rail between or beside the wheels.
    pub uplift: At<Length>,
    /// Greatest moment with tension in the foot.
    pub sagging_moment: At<Moment>,
    /// Greatest moment with tension in the head.
    pub hogging_moment: At<Moment>,
    /// Greatest tensile bending stress in the foot.
    pub foot_stress: Pressure,
    /// Greatest bending stress in the head, tensile or compressive.
    pub head_stress: Option<Pressure>,
    /// Load of the most loaded sleeper from one rail.
    pub sleeper_load: Force,
    /// Pressure between that sleeper and the ballast.
    pub contact_pressure: Pressure,
    /// Pressure under the ballast below that sleeper.
    pub pressure_under_ballast: Pressure,
}

fn check(input: &Track) -> Result<(), Vec<InputError>> {
    let mut errors = Vec::new();
    let e = &mut errors;
    RAIL_ELASTICITY.check("rail.elasticity", input.rail.elasticity, e);
    RAIL_SECOND_MOMENT.check("rail.second_moment", input.rail.second_moment, e);
    RAIL_SECTION_MODULUS.check("rail.section_modulus_foot", input.rail.section_modulus_foot, e);
    if let Some(head) = input.rail.section_modulus_head {
        RAIL_SECTION_MODULUS.check("rail.section_modulus_head", head, e);
    }
    SLEEPER_SPACING.check("sleeper_spacing", input.sleeper_spacing, e);
    CONTACT_WIDTH.check("contact_width", input.contact_width, e);
    CONTACT_LENGTH.check("contact_length", input.contact_length, e);
    RAIL_DISTANCE.check("rail_distance", input.rail_distance, e);
    if input.contact_width > input.sleeper_spacing {
        e.push(InputError::invalid(
            "contact_width",
            "the sleepers would overlap: wider than sleeper_spacing",
        ));
    }
    if input.contact_length > input.rail_distance {
        e.push(InputError::invalid(
            "contact_length",
            "the loaded areas of the two rails would overlap: longer than rail_distance",
        ));
    }
    under_ballast::BALLAST_THICKNESS.check("ballast_thickness", input.ballast_thickness, e);
    if let under_ballast::Method::LoadSpread { angle } = input.under_ballast {
        under_ballast::SPREAD_ANGLE.check("under_ballast.angle", angle, e);
    }
    if input.wheels.is_empty() || input.wheels.len() > MAX_WHEELS {
        let problem = format!(
            "{} wheels given; 1 to {MAX_WHEELS} are accepted",
            input.wheels.len()
        );
        e.push(InputError::invalid("wheels", problem));
    }
    for (i, wheel) in input.wheels.iter().enumerate() {
        WHEEL_POSITION.check(&format!("wheels[{i}].position"), wheel.position, e);
        WHEEL_LOAD.check(&format!("wheels[{i}].load"), wheel.load, e);
    }
    input.dynamic.check(e);
    finish(errors)
}

/// Track modulus and characteristic length, both inside their validity range.
fn elasticity(input: &Track) -> Result<(TrackModulus, Length), Vec<InputError>> {
    let mut errors = Vec::new();
    let modulus = match input.foundation {
        Foundation::TrackModulus(k) => k,
        Foundation::SupportStiffness(c) => c / input.sleeper_spacing,
        Foundation::BeddingModulus(c) => {
            c * (input.contact_width * input.contact_length) / input.sleeper_spacing
        }
    };
    TRACK_MODULUS.check("foundation (as track modulus)", modulus, &mut errors);
    finish(errors)?;

    let bending = input.rail.elasticity * input.rail.second_moment;
    // Λ⁴ = 4EI/k: N·m² over N/m² leaves m⁴, which has no type of its own as a power of a length.
    let length = Length::new(libm::sqrt(libm::sqrt(4.0 * bending.si() / modulus.si())));
    let ratio = input.sleeper_spacing / length;
    if ratio > MAX_SPACING_RATIO {
        let problem = format!(
            "the spacing is {ratio:.2} times the characteristic length of {:.3} m; evenly spread support holds up \
             to {MAX_SPACING_RATIO:.1}",
            length.si()
        );
        return Err(Vec::from([InputError::invalid("sleeper_spacing", problem)]));
    }
    Ok((modulus, length))
}

/// Zimmermann's line of influence for the deflection.
fn eta(xi: f64) -> f64 {
    libm::exp(-xi) * (libm::cos(xi) + libm::sin(xi))
}

/// Zimmermann's line of influence for the bending moment.
fn mu(xi: f64) -> f64 {
    libm::exp(-xi) * (libm::cos(xi) - libm::sin(xi))
}

/// Calculates the track.
///
/// # Errors
///
/// Every field outside its validity range.
pub fn calculate(input: &Track) -> Result<TrackResult, Vec<InputError>> {
    check(input)?;
    let (modulus, length) = elasticity(input)?;
    let factors = input.dynamic.factors();
    let ballast_over_rail = factors.ballast / factors.rail;
    let formation_over_rail = factors.formation / factors.rail;

    let deflection_at = |x: Length| {
        let sum = input.wheels.iter().fold(Force::new(0.0), |sum, wheel| {
            sum + wheel.load * factors.rail * eta(((x.si() - wheel.position.si()) / length.si()).abs())
        });
        sum / (modulus * length * 2.0)
    };
    let moment_at = |x: Length| {
        input.wheels.iter().fold(Moment::new(0.0), |sum, wheel| {
            let xi = ((x.si() - wheel.position.si()) / length.si()).abs();
            sum + wheel.load * factors.rail * length * (mu(xi) / 4.0)
        })
    };

    let mut places: Vec<f64> = input.wheels.iter().map(|wheel| wheel.position.si()).collect();
    places.sort_by(f64::total_cmp);
    let search = |f: &dyn Fn(Length) -> f64| {
        let nothing = Extreme { at: 0.0, value: 0.0 };
        greatest(&|x| f(Length::new(x)), &places, length.si()).unwrap_or(nothing)
    };
    let deflection = search(&|x| deflection_at(x).si());
    let uplift = search(&|x| -deflection_at(x).si());
    let sagging = search(&|x| moment_at(x).si());
    let hogging = search(&|x| -moment_at(x).si());
    let sagging_moment = Moment::new(sagging.value);
    let hogging_moment = Moment::new(hogging.value.max(0.0));

    let support = modulus * input.sleeper_spacing;
    let load_at = |x: Length| support * deflection_at(x);
    let sleeper = Length::new(deflection.at);
    let sleeper_load = load_at(sleeper);
    let contact_pressure = sleeper_load * ballast_over_rail / (input.contact_width * input.contact_length);
    let geometry = Geometry {
        contact_width: input.contact_width,
        contact_length: input.contact_length,
        sleeper_spacing: input.sleeper_spacing,
        rail_distance: input.rail_distance,
        ballast_thickness: input.ballast_thickness,
    };
    let pressure_under_ballast = match input.under_ballast {
        under_ballast::Method::LoadSpread { angle } => {
            under_ballast::load_spread(sleeper_load * formation_over_rail, &geometry, angle)
        }
        under_ballast::Method::Boussinesq => {
            let load_of = |j: i32| {
                let load = load_at(sleeper + input.sleeper_spacing * f64::from(j)) * formation_over_rail;
                Force::new(load.si().max(0.0))
            };
            under_ballast::boussinesq(load_of, &geometry)
        }
    };

    Ok(TrackResult {
        characteristic_length: length,
        track_modulus: modulus,
        factors,
        deflection: At {
            value: Length::new(deflection.value),
            position: sleeper,
        },
        uplift: At {
            value: Length::new(uplift.value.max(0.0)),
            position: Length::new(uplift.at),
        },
        sagging_moment: At {
            value: sagging_moment,
            position: Length::new(sagging.at),
        },
        hogging_moment: At {
            value: hogging_moment,
            position: Length::new(hogging.at),
        },
        foot_stress: sagging_moment / input.rail.section_modulus_foot,
        head_stress: input.rail.section_modulus_head.map(|head| {
            let greater = if sagging_moment > hogging_moment {
                sagging_moment
            } else {
                hogging_moment
            };
            greater / head
        }),
        sleeper_load,
        contact_pressure,
        pressure_under_ballast,
    })
}
