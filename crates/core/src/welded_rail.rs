//! Continuous welded rail: thermal force, neutral temperature, breathing length at a free end, and the gap after a
//! rail break. Everything is for one rail.

use alloc::format;
use alloc::vec::Vec;

use crate::error::{finish, InputError, ValidRange, OWN_BOUND};
use crate::formula::functions::{ln, not_negative, sqrt};
use crate::formula::{formulas, Law};
use crate::method::Method as MethodInfo;
use crate::trace::{Content, Index, Off, Recorder, Trace, Traced};
use crate::track::RAIL_ELASTICITY;
use crate::units::{Area, Force, Length, LineForce, Pressure, Quantity, Temperature, ThermalExpansion};

formulas! {
    /// Neutral temperature after tensioning
    tensioned_temperature: T_n = |
        T_r: Temperature = "rail temperature during the work",
        Delta_L: Length = "extension by the tensors",
        L_f: Length = "freed length",
        alpha: ThermalExpansion = "thermal expansion of the rail",
    | -> Temperature { T_r + Delta_L / L_f / alpha }

    /// Tensile thermal force at the lowest rail temperature
    tensile_force: N = |
        E: Pressure = "modulus of elasticity of the rail",
        A: Area = "cross-section of the rail",
        alpha: ThermalExpansion = "thermal expansion of the rail",
        T_n: Temperature = "neutral temperature",
        T_min: Temperature = "lowest rail temperature",
    | -> Force { E * A * not_negative(alpha * (T_n - T_min)) }

    /// Compressive thermal force at the highest rail temperature
    compressive_force: N = |
        E: Pressure = "modulus of elasticity of the rail",
        A: Area = "cross-section of the rail",
        alpha: ThermalExpansion = "thermal expansion of the rail",
        T_max: Temperature = "highest rail temperature",
        T_n: Temperature = "neutral temperature",
    | -> Force { E * A * not_negative(alpha * (T_max - T_n)) }

    /// Thermal stress
    thermal_stress: sigma = |
        N: Force = "thermal force",
        A: Area = "cross-section of the rail",
    | -> Pressure { N / A }

    /// Breathing length with constant resistance
    constant_length: L = |
        N: Force = "thermal force",
        r: LineForce = "longitudinal resistance for one rail",
    | -> Length { N / r }

    /// Movement of a free end with constant resistance
    constant_movement: u = |
        L: Length = "breathing length",
        N: Force = "thermal force",
        E: Pressure = "modulus of elasticity of the rail",
        A: Area = "cross-section of the rail",
    | -> Length { L * (N / (E * A) / 2.0) }

    /// Characteristic length of the elastic part, 1/β
    elastic_length: lambda = |
        E: Pressure = "modulus of elasticity of the rail",
        A: Area = "cross-section of the rail",
        u_0: Length = "displacement where sliding begins",
        r: LineForce = "longitudinal resistance in sliding",
    | -> Length { Length::new(sqrt((E * A * u_0 / r).si())) }

    /// Force at which sliding begins
    elastic_force: N_0 = |
        E: Pressure = "modulus of elasticity of the rail",
        A: Area = "cross-section of the rail",
        u_0: Length = "displacement where sliding begins",
        lambda: Length = "characteristic length of the elastic part",
    | -> Force { E * A * (u_0 / lambda) }

    /// Breathing length without sliding, to where 99 % of the force acts
    elastic_breathing: L = |
        lambda: Length = "characteristic length of the elastic part",
    | -> Length { lambda * -ln(1.0 - 0.99) }

    /// Movement of a free end without sliding
    elastic_movement: u = |
        lambda: Length = "characteristic length of the elastic part",
        N: Force = "thermal force",
        E: Pressure = "modulus of elasticity of the rail",
        A: Area = "cross-section of the rail",
    | -> Length { lambda * (N / (E * A)) }

    /// Length on which the rail slides
    sliding_length: L_s = |
        N: Force = "thermal force",
        N_0: Force = "force at which sliding begins",
        r: LineForce = "longitudinal resistance in sliding",
    | -> Length { (N - N_0) / r }

    /// Movement of a free end with sliding
    sliding_movement: u = |
        u_0: Length = "displacement where sliding begins",
        L_s: Length = "length on which the rail slides",
        lambda: Length = "characteristic length of the elastic part",
        N: Force = "thermal force",
        N_0: Force = "force at which sliding begins",
        E: Pressure = "modulus of elasticity of the rail",
        A: Area = "cross-section of the rail",
    | -> Length { u_0 + L_s * (u_0 / lambda) + L_s * ((N - N_0) / (E * A) / 2.0) }

    /// Breathing length with sliding, to where 99 % of the force acts
    sliding_breathing: L = |
        L_s: Length = "length on which the rail slides",
        lambda: Length = "characteristic length of the elastic part",
        N: Force = "thermal force",
        N_0: Force = "force at which sliding begins",
    | -> Length { L_s + lambda * -ln((1.0 - 0.99) * (N / N_0)) }

    /// Breathing length, where 99 % of the force is reached while the rail still slides
    all_sliding_breathing: L = |
        N: Force = "thermal force",
        r: LineForce = "longitudinal resistance in sliding",
    | -> Length { N * 0.99 / r }

    /// Gap after a rail break
    break_gap: g = |
        u: Length = "movement of a free end at the lowest temperature",
    | -> Length { u * 2.0 }
}

/// Thermal force of a restrained rail.
pub const THERMAL_FORCE: MethodInfo = MethodInfo {
    id: "thermal_force",
    title: "Thermal force of a fully restrained rail",
    laws: &[
        Law::Formula(&tensile_force::FORMULA),
        Law::Formula(&compressive_force::FORMULA),
        Law::Formula(&thermal_stress::FORMULA),
    ],
    remark: "",
    source:
        "C. Esveld, Modern Railway Track, digital edition 4.1, section 7.3.2, eq. (7.55); A. Lau, Railway \
             Engineering Compendium, chapter 11, eq. (11.3), railwayengineering.no",
    validity:
        "Elastic steel, straight track, no movement of the rail in the middle, no creep and no braking force.",
};

/// Neutral temperature given by the user.
pub const NEUTRAL_GIVEN: MethodInfo = MethodInfo {
    id: "given",
    title: "Neutral temperature given by the user",
    laws: &[],
    remark: "The neutral temperature is used as given.",
    source: "The user's input",
    validity: "Neutral temperatures from −20 °C to 60 °C.",
};

/// Neutral temperature from tensioning.
pub const NEUTRAL_TENSIONING: MethodInfo = MethodInfo {
    id: "tensioning",
    title: "Neutral temperature from the extension of a freed rail",
    laws: &[Law::Formula(&tensioned_temperature::FORMULA)],
    remark: "",
    source: "SŽ S3/2 (2024), Bezstyková kolej, annex L; A. Lau, Railway Engineering Compendium, chapter 11, \
             railwayengineering.no",
    validity:
        "The rail lies free of friction over the whole length L_f and is fixed at both ends of it. The result \
               must lie between −20 °C and 60 °C.",
};

/// Constant longitudinal resistance.
pub const CONSTANT_RESISTANCE: MethodInfo = MethodInfo {
    id: "constant",
    title: "Constant longitudinal resistance (rigid-plastic)",
    laws: &[
        Law::Formula(&constant_length::FORMULA),
        Law::Formula(&constant_movement::FORMULA),
        Law::Formula(&break_gap::FORMULA),
    ],
    remark: "",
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
    laws: &[
        Law::Formula(&elastic_length::FORMULA),
        Law::Formula(&elastic_force::FORMULA),
        Law::Formula(&elastic_breathing::FORMULA),
        Law::Formula(&elastic_movement::FORMULA),
        Law::Formula(&sliding_length::FORMULA),
        Law::Formula(&sliding_movement::FORMULA),
        Law::Formula(&sliding_breathing::FORMULA),
        Law::Formula(&all_sliding_breathing::FORMULA),
        Law::Formula(&break_gap::FORMULA),
    ],
    remark: "The resistance grows evenly up to the displacement u_0 and stays the same beyond it. The rail slides where N \
             is above N_0. The breathing length reaches to where 99 % of the thermal force acts.",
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
            &[],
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

/// The rail as the formulas need it.
struct Rail {
    elasticity: Traced<Pressure>,
    area: Traced<Area>,
    expansion: Traced<ThermalExpansion>,
}

/// The resistance as the formulas need it.
#[derive(Clone, Copy)]
enum Hold {
    Constant {
        resistance: Traced<LineForce>,
    },
    ElasticPlastic {
        resistance: Traced<LineForce>,
        displacement: Traced<Length>,
        /// Characteristic length of the elastic part.
        decay: Traced<Length>,
        /// Force at which sliding begins.
        elastic: Traced<Force>,
    },
}

/// How far from a free end the rail moves, and how much the end itself moves.
#[derive(Clone, Copy)]
struct Breathing {
    length: Traced<Length>,
    movement: Traced<Length>,
}

impl Hold {
    fn new<R: Recorder>(resistance: Resistance, rail: &Rail, r: &mut R) -> Self {
        const FIELD: &str = "resistance.resistance";
        match resistance {
            Resistance::Constant { resistance } => Self::Constant {
                resistance: r.input("r", "longitudinal resistance for one rail", FIELD, resistance),
            },
            Resistance::ElasticPlastic {
                resistance,
                elastic_displacement,
            } => {
                let resistance = r.input("r", "longitudinal resistance in sliding", FIELD, resistance);
                let displacement = r.input(
                    "u_0",
                    "displacement where sliding begins",
                    "resistance.elastic_displacement",
                    elastic_displacement,
                );
                let decay = elastic_length::step(r, rail.elasticity, rail.area, displacement, resistance);
                let elastic = elastic_force::step(r, rail.elasticity, rail.area, displacement, decay);
                Self::ElasticPlastic {
                    resistance,
                    displacement,
                    decay,
                    elastic,
                }
            }
        }
    }

    fn breathing<R: Recorder>(self, force: Traced<Force>, rail: &Rail, r: &mut R) -> Breathing {
        let Rail { elasticity, area, .. } = *rail;
        match self {
            Self::Constant { resistance } => {
                let length = constant_length::step(r, force, resistance);
                // Half the strain of the full force over the breathing length: the force falls evenly to zero.
                let movement = constant_movement::step(r, length, force, elasticity, area);
                Breathing { length, movement }
            }
            Self::ElasticPlastic { decay, elastic, .. } if force.value <= elastic.value => {
                let length = if force.value.si() > 0.0 {
                    elastic_breathing::step(r, decay)
                } else {
                    r.name(
                        "L",
                        "breathing length: without a force nothing moves",
                        Length::new(0.0),
                        || Content::Fixed,
                    )
                };
                let movement = elastic_movement::step(r, decay, force, elasticity, area);
                Breathing { length, movement }
            }
            Self::ElasticPlastic {
                resistance,
                displacement,
                decay,
                elastic,
            } => {
                let sliding = sliding_length::step(r, force, elastic, resistance);
                let movement =
                    sliding_movement::step(r, displacement, sliding, decay, force, elastic, elasticity, area);
                // The released force falls as e^(−x/λ) beyond the sliding part, from the elastic force on. Where that is
                // already below 1 % of N, the end lies inside the sliding part.
                let length = if (1.0 - 0.99) * (force.value / elastic.value) < 1.0 {
                    sliding_breathing::step(r, sliding, decay, force, elastic)
                } else {
                    all_sliding_breathing::step(r, force, resistance)
                };
                Breathing { length, movement }
            }
        }
    }
}

/// Calculates the welded rail.
///
/// # Errors
///
/// Every field outside its validity range, or a rail too short for full restraint in its middle.
pub fn calculate(input: &WeldedRail) -> Result<WeldedRailResult, Vec<InputError>> {
    calculate_with(input, &mut Off)
}

/// Calculates the welded rail and records every step.
///
/// # Errors
///
/// As [`calculate`].
pub fn trace(input: &WeldedRail) -> Result<(WeldedRailResult, Trace), Vec<InputError>> {
    let mut trace = Trace::default();
    calculate_with(input, &mut trace).map(|result| (result, trace))
}

fn neutral_temperature<R: Recorder>(
    input: &WeldedRail,
    expansion: Traced<ThermalExpansion>,
    r: &mut R,
) -> Result<Traced<Temperature>, Vec<InputError>> {
    match input.neutral {
        Neutral::Given(temperature) => {
            Ok(r.input("T_n", "neutral temperature", "neutral.temperature", temperature))
        }
        Neutral::Tensioning {
            rail_temperature,
            freed_length,
            extension,
        } => {
            let rail_temperature = r.input(
                "T_r",
                "rail temperature during the work",
                "neutral.rail_temperature",
                rail_temperature,
            );
            let extension = r.input(
                "Delta_L",
                "extension by the tensors",
                "neutral.extension",
                extension,
            );
            let freed = r.input("L_f", "freed length", "neutral.freed_length", freed_length);
            let temperature = tensioned_temperature::step(r, rail_temperature, extension, freed, expansion);
            let mut errors = Vec::new();
            NEUTRAL_TEMPERATURE.check("neutral (from tensioning)", temperature.value, &mut errors);
            finish(errors)?;
            Ok(temperature)
        }
    }
}

fn calculate_with<R: Recorder>(input: &WeldedRail, r: &mut R) -> Result<WeldedRailResult, Vec<InputError>> {
    check(input)?;
    let rail = Rail {
        elasticity: r.input(
            "E",
            "modulus of elasticity of the rail",
            "rail.elasticity",
            input.elasticity,
        ),
        area: r.input("A", "cross-section of the rail", "rail.area", input.area),
        expansion: r.input(
            "alpha",
            "thermal expansion of the rail",
            "rail.expansion",
            input.expansion,
        ),
    };
    let neutral = neutral_temperature(input, rail.expansion, r)?;
    r.result("neutral_temperature", neutral);
    let hold = Hold::new(input.resistance, &rail, r);

    let lowest = r.input(
        "T_min",
        "lowest rail temperature",
        "lowest_temperature",
        input.lowest_temperature,
    );
    let highest = r.input(
        "T_max",
        "highest rail temperature",
        "highest_temperature",
        input.highest_temperature,
    );
    r.at(Index::Cold);
    let tension = tensile_force::step(r, rail.elasticity, rail.area, rail.expansion, neutral, lowest);
    let tensile_stress = thermal_stress::step(r, tension, rail.area);
    let cold = hold.breathing(tension, &rail, r);
    let gap = break_gap::step(r, cold.movement);

    r.at(Index::Hot);
    let compression =
        compressive_force::step(r, rail.elasticity, rail.area, rail.expansion, highest, neutral);
    let compressive_stress = thermal_stress::step(r, compression, rail.area);
    let hot = hold.breathing(compression, &rail, r);

    r.at(Index::Whole);
    let mut greater = |a: Traced<Length>, b: Traced<Length>, name, meaning| {
        let value = if a.value > b.value { a.value } else { b.value };
        r.name(name, meaning, value, || Content::Greatest {
            of: Vec::from([a.node, b.node]),
        })
    };
    let breathing_length = greater(
        cold.length,
        hot.length,
        "L_max",
        "greater breathing length of the two temperatures",
    );
    let end_movement = greater(
        cold.movement,
        hot.movement,
        "u_max",
        "greater movement of a free end of the two temperatures",
    );
    r.result("tensile_force", tension);
    r.result("compressive_force", compression);
    r.result("tensile_stress", tensile_stress);
    r.result("compressive_stress", compressive_stress);
    r.result("breathing_length", breathing_length);
    r.result("end_movement", end_movement);
    r.result("break_gap", gap);

    if input.rail_length < breathing_length.value * 2.0 {
        return Err(Vec::from([InputError::invalid(
            "rail_length",
            "{} m is shorter than two breathing lengths of {} m, so no part of the rail is fully restrained and the \
             formulas do not hold",
            &[
                format!("{:.1}", input.rail_length.si()),
                format!("{:.1}", breathing_length.value.si()),
            ],
        )]));
    }
    Ok(WeldedRailResult {
        neutral_temperature: neutral.value,
        tensile_force: tension.value,
        compressive_force: compression.value,
        tensile_stress: tensile_stress.value,
        compressive_stress: compressive_stress.value,
        breathing_length: breathing_length.value,
        end_movement: end_movement.value,
        break_gap: gap.value,
        full_break_gap: input.rail_length.si() >= 4.0 * cold.length.value.si(),
    })
}
