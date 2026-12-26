//! Continuous welded rail: thermal force, neutral temperature, breathing length at a free end, and the gap after a
//! rail break. Everything is for one rail.

use alloc::format;
use alloc::vec::Vec;

use crate::error::{finish, InputError, ValidRange, OWN_BOUND};
use crate::method::Method as MethodInfo;
use crate::track::RAIL_ELASTICITY;
use crate::units::{Area, Force, Length, LineForce, Pressure, Quantity, Temperature, ThermalExpansion};

/// Thermal force of a restrained rail.
pub const THERMAL_FORCE: MethodInfo = MethodInfo {
    id: "thermal_force",
    title: "Thermal force of a fully restrained rail",
    formula: "N = E·A·α·|T_n − T|, σ = N/A: tension below the neutral temperature T_n, compression above it. Units: \
              E, σ in Pa; A in m²; α in 1/K; T in °C; N in N.",
    source: "C. Esveld, Modern Railway Track, digital edition 4.1, section 7.3.2, eq. (7.55); A. Lau, Railway \
             Engineering Compendium, chapter 11, eq. (11.3), railwayengineering.no",
    validity: "Elastic steel, straight track, no movement of the rail in the middle, no creep and no braking force.",
};

/// Neutral temperature given by the user.
pub const NEUTRAL_GIVEN: MethodInfo = MethodInfo {
    id: "given",
    title: "Neutral temperature given by the user",
    formula: "T_n is used as given, in °C.",
    source: "The user's input",
    validity: "Neutral temperatures from −20 °C to 60 °C.",
};

/// Neutral temperature from tensioning.
pub const NEUTRAL_TENSIONING: MethodInfo = MethodInfo {
    id: "tensioning",
    title: "Neutral temperature from the extension of a freed rail",
    formula: "T_n = T_r + ΔL/(α·L), for a freed length L at the rail temperature T_r that is extended by ΔL. Units: \
              T in °C; L, ΔL in m; α in 1/K.",
    source: "SŽ S3/2 (2024), Bezstyková kolej, annex L; A. Lau, Railway Engineering Compendium, chapter 11, \
             railwayengineering.no",
    validity: "The rail lies free of friction over the whole length L and is fixed at both ends of it. The result \
               must lie between −20 °C and 60 °C.",
};

/// Constant longitudinal resistance.
pub const CONSTANT_RESISTANCE: MethodInfo = MethodInfo {
    id: "constant",
    title: "Constant longitudinal resistance (rigid-plastic)",
    formula: "Breathing length L = N/r; movement of a free end u = N²/(2·E·A·r); gap after a break g = N²/(E·A·r), \
              which is twice u. Units: N in N; r in N/m; E in Pa; A in m²; L, u, g in m.",
    source: "C. Esveld, Modern Railway Track, digital edition 4.1, section 7.3.2, eq. (7.56) to (7.59) and fig. 7.23. \
             The gap as twice the movement of an end: J. Holzfeind et al. (eds., 2026), Handbook Railway Infrastructure, \
             section 2.2.2; G. Samavedam et al. (1997), Investigation on CWR longitudinal restraint behavior in \
             winter rail break and summer destressing operations, DOT/FRA/ORD-97/01",
    validity: "Quasi-static, one temperature along the rail, the same resistance on both sides, no resistance of a \
               joint. The rail must be at least twice as long as the breathing length.",
};

/// Elastic-plastic longitudinal resistance.
pub const ELASTIC_PLASTIC_RESISTANCE: MethodInfo = MethodInfo {
    id: "elastic_plastic",
    title: "Elastic-plastic longitudinal resistance (bilinear)",
    formula: "The resistance grows as r·u/u0 up to the displacement u0 and stays r beyond it. β = √(r/(u0·E·A)). \
              Where N ≤ E·A·β·u0: u = N/(E·A·β). Otherwise the sliding length is L_s = (N − E·A·β·u0)/r and \
              u = u0 + β·u0·L_s + r·L_s²/(2·E·A). Gap after a break g = 2u. The breathing length reaches to where \
              99 % of N acts: L_s plus the elastic part. Units as in constant; u0 in m; β in 1/m.",
    source: "The bilinear law: EN 1991-2, 6.5.4.4; J. Vendel et al. (2022), Comprehensive verification of the \
             behavior of the continuous welded rail on the bridge, Acta Polytechnica CTU Proceedings 35. The elastic \
             and the plastic part each: C. Esveld, Modern Railway Track, digital edition 4.1, section 7.3.2, eq. \
             (7.56) to (7.64). The two are joined here where sliding begins, which the tests prove",
    validity: "Loading in one direction only: the path back after a change of temperature is not followed. Otherwise \
               as in constant.",
};

/// Accepted cross-section of the rail.
pub const RAIL_AREA: ValidRange = ValidRange {
    unit: "cm²",
    si_per_unit: 1e-4,
    min: 20.0,
    max: 120.0,
    reason: OWN_BOUND,
};
/// Accepted thermal expansion of rail steel.
pub const EXPANSION: ValidRange = ValidRange {
    unit: "10⁻⁶/K",
    si_per_unit: 1e-6,
    min: 10.0,
    max: 13.0,
    reason: OWN_BOUND,
};
/// Accepted rail temperature.
pub const RAIL_TEMPERATURE: ValidRange = ValidRange {
    unit: "°C",
    si_per_unit: 1.0,
    min: -60.0,
    max: 80.0,
    reason: OWN_BOUND,
};
/// Accepted neutral temperature.
pub const NEUTRAL_TEMPERATURE: ValidRange = ValidRange {
    unit: "°C",
    si_per_unit: 1.0,
    min: -20.0,
    max: 60.0,
    reason: OWN_BOUND,
};
/// Accepted longitudinal resistance of one rail.
pub const RESISTANCE: ValidRange = ValidRange {
    unit: "kN/m",
    si_per_unit: 1e3,
    min: 1.0,
    max: 100.0,
    reason: OWN_BOUND,
};
/// Accepted displacement at which the resistance is reached.
pub const ELASTIC_DISPLACEMENT: ValidRange = ValidRange {
    unit: "mm",
    si_per_unit: 1e-3,
    min: 0.01,
    max: 10.0,
    reason: OWN_BOUND,
};
/// Accepted length of the welded rail.
pub const RAIL_LENGTH: ValidRange = ValidRange {
    unit: "m",
    si_per_unit: 1.0,
    min: 20.0,
    max: 1e6,
    reason: OWN_BOUND,
};
/// Accepted length freed for tensioning.
pub const FREED_LENGTH: ValidRange = ValidRange {
    unit: "m",
    si_per_unit: 1.0,
    min: 10.0,
    max: 2000.0,
    reason: OWN_BOUND,
};
/// Accepted extension.
pub const EXTENSION: ValidRange = ValidRange {
    unit: "mm",
    si_per_unit: 1e-3,
    min: 0.0,
    max: 2000.0,
    reason: OWN_BOUND,
};

/// Share of the thermal force at which the breathing length ends in the elastic-plastic model.
const RESTRAINED_SHARE: f64 = 0.99;

/// How the neutral temperature is found.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Neutral {
    /// See [`NEUTRAL_GIVEN`].
    Given(Temperature),
    /// See [`NEUTRAL_TENSIONING`].
    Tensioning {
        /// Temperature of the rail during the work.
        rail_temperature: Temperature,
        /// Freed length.
        freed_length: Length,
        /// Extension by the tensors.
        extension: Length,
    },
}

/// The longitudinal resistance of the track, for one rail.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Resistance {
    /// See [`CONSTANT_RESISTANCE`].
    Constant {
        /// Resistance `r`.
        resistance: LineForce,
    },
    /// See [`ELASTIC_PLASTIC_RESISTANCE`].
    ElasticPlastic {
        /// Resistance `r` in sliding.
        resistance: LineForce,
        /// Displacement `u0` at which sliding begins.
        elastic_displacement: Length,
    },
}

impl Neutral {
    /// The description of the method.
    #[must_use]
    pub const fn info(&self) -> &'static MethodInfo {
        match self {
            Self::Given(_) => &NEUTRAL_GIVEN,
            Self::Tensioning { .. } => &NEUTRAL_TENSIONING,
        }
    }
}

impl Resistance {
    /// The description of the method.
    #[must_use]
    pub const fn info(&self) -> &'static MethodInfo {
        match self {
            Self::Constant { .. } => &CONSTANT_RESISTANCE,
            Self::ElasticPlastic { .. } => &ELASTIC_PLASTIC_RESISTANCE,
        }
    }
}

/// The input.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeldedRail {
    /// Modulus of elasticity.
    pub elasticity: Pressure,
    /// Cross-section of the rail.
    pub area: Area,
    /// Coefficient of thermal expansion.
    pub expansion: ThermalExpansion,
    /// Neutral temperature.
    pub neutral: Neutral,
    /// Lowest rail temperature.
    pub lowest_temperature: Temperature,
    /// Highest rail temperature.
    pub highest_temperature: Temperature,
    /// Longitudinal resistance.
    pub resistance: Resistance,
    /// Length of the welded rail.
    pub rail_length: Length,
}

/// The results, all as magnitudes except the neutral temperature.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeldedRailResult {
    /// Neutral temperature.
    pub neutral_temperature: Temperature,
    /// Greatest tensile force, at the lowest temperature.
    pub tensile_force: Force,
    /// Greatest compressive force, at the highest temperature.
    pub compressive_force: Force,
    /// Greatest tensile thermal stress.
    pub tensile_stress: Pressure,
    /// Greatest compressive thermal stress.
    pub compressive_stress: Pressure,
    /// Greater breathing length of the two temperatures.
    pub breathing_length: Length,
    /// Greater movement of a free end from its place at the neutral temperature.
    pub end_movement: Length,
    /// Gap after a break at the lowest temperature.
    pub break_gap: Length,
    /// Whether the rail is long enough for a break in its middle to open fully: four breathing lengths. In a
    /// shorter rail the gap is smaller than the one given.
    pub full_break_gap: bool,
}

fn check(input: &WeldedRail) -> Result<(), Vec<InputError>> {
    let mut errors = Vec::new();
    let e = &mut errors;
    RAIL_ELASTICITY.check("rail.elasticity", input.elasticity, e);
    RAIL_AREA.check("rail.area", input.area, e);
    EXPANSION.check("rail.expansion", input.expansion, e);
    match input.neutral {
        Neutral::Given(temperature) => NEUTRAL_TEMPERATURE.check("neutral.temperature", temperature, e),
        Neutral::Tensioning {
            rail_temperature,
            freed_length,
            extension,
        } => {
            RAIL_TEMPERATURE.check("neutral.rail_temperature", rail_temperature, e);
            FREED_LENGTH.check("neutral.freed_length", freed_length, e);
            EXTENSION.check("neutral.extension", extension, e);
        }
    }
    RAIL_TEMPERATURE.check("lowest_temperature", input.lowest_temperature, e);
    RAIL_TEMPERATURE.check("highest_temperature", input.highest_temperature, e);
    if input.lowest_temperature > input.highest_temperature {
        e.push(InputError::invalid(
            "lowest_temperature",
            "it is above highest_temperature",
        ));
    }
    match input.resistance {
        Resistance::Constant { resistance } => RESISTANCE.check("resistance.resistance", resistance, e),
        Resistance::ElasticPlastic {
            resistance,
            elastic_displacement,
        } => {
            RESISTANCE.check("resistance.resistance", resistance, e);
            ELASTIC_DISPLACEMENT.check("resistance.elastic_displacement", elastic_displacement, e);
        }
    }
    RAIL_LENGTH.check("rail_length", input.rail_length, e);
    finish(errors)
}

/// How far from a free end the rail moves, and how much the end itself moves.
#[derive(Clone, Copy)]
struct Breathing {
    length: Length,
    movement: Length,
}

fn breathing(force: Force, input: &WeldedRail) -> Breathing {
    let rail_stiffness = input.elasticity * input.area;
    match input.resistance {
        Resistance::Constant { resistance } => {
            let length = force / resistance;
            // Half the strain of the full force over the breathing length: the force falls evenly to zero.
            Breathing {
                length,
                movement: length * (force / rail_stiffness / 2.0),
            }
        }
        Resistance::ElasticPlastic {
            resistance,
            elastic_displacement,
        } => {
            // β·u0, without unit, is the strain where sliding begins; 1/β is the length of the elastic part.
            let decay = Length::new(libm::sqrt(
                (rail_stiffness * elastic_displacement / resistance).si(),
            ));
            let strain = elastic_displacement / decay;
            let elastic_force = rail_stiffness * strain;
            let hidden = 1.0 - RESTRAINED_SHARE;
            if force <= elastic_force {
                let length = if force.si() > 0.0 {
                    decay * -libm::log(hidden)
                } else {
                    Length::new(0.0)
                };
                return Breathing {
                    length,
                    movement: decay * (force / rail_stiffness),
                };
            }
            let over = force + elastic_force * -1.0;
            let sliding = over / resistance;
            let movement = elastic_displacement + sliding * strain + sliding * (over / rail_stiffness / 2.0);
            // The released force falls as e^(−βx) beyond the sliding part, from the elastic force on. Where that is
            // already below 1 % of N, the end lies inside the sliding part.
            let missing = hidden * (force / elastic_force);
            let length = if missing < 1.0 {
                sliding + decay * -libm::log(missing)
            } else {
                (force * RESTRAINED_SHARE) / resistance
            };
            Breathing { length, movement }
        }
    }
}

/// Calculates the welded rail.
///
/// # Errors
///
/// Every field outside its validity range, or a rail too short for full restraint in its middle.
pub fn calculate(input: &WeldedRail) -> Result<WeldedRailResult, Vec<InputError>> {
    check(input)?;
    let neutral_temperature = match input.neutral {
        Neutral::Given(temperature) => temperature,
        Neutral::Tensioning {
            rail_temperature,
            freed_length,
            extension,
        } => {
            let strain = extension / freed_length;
            let temperature = Temperature::new(rail_temperature.si() + strain / input.expansion.si());
            let mut errors = Vec::new();
            NEUTRAL_TEMPERATURE.check("neutral (from tensioning)", temperature, &mut errors);
            finish(errors)?;
            temperature
        }
    };
    let force_at = |warmer: Temperature, colder: Temperature| {
        let strain = input.expansion * (warmer - colder);
        input.elasticity * input.area * strain.max(0.0)
    };
    let tensile_force = force_at(neutral_temperature, input.lowest_temperature);
    let compressive_force = force_at(input.highest_temperature, neutral_temperature);
    let cold = breathing(tensile_force, input);
    let hot = breathing(compressive_force, input);
    let greater = |a: Length, b: Length| if a > b { a } else { b };
    let breathing_length = greater(cold.length, hot.length);
    if input.rail_length < breathing_length * 2.0 {
        let problem = format!(
            "{:.1} m is shorter than two breathing lengths of {:.1} m, so no part of the rail is fully restrained and \
             the formulas do not hold",
            input.rail_length.si(),
            breathing_length.si()
        );
        return Err(Vec::from([InputError::invalid("rail_length", problem)]));
    }
    Ok(WeldedRailResult {
        neutral_temperature,
        tensile_force,
        compressive_force,
        tensile_stress: tensile_force / input.area,
        compressive_stress: compressive_force / input.area,
        breathing_length,
        end_movement: greater(cold.movement, hot.movement),
        break_gap: cold.movement * 2.0,
        full_break_gap: input.rail_length.si() >= 4.0 * cold.length.si(),
    })
}
