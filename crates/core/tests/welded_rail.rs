//! Proof of the welded rail. Tolerances: see docs/verification.md.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

mod support;

use coypu_designer_core::units::*;
use coypu_designer_core::welded_rail::{calculate, Neutral, Resistance, WeldedRail, WeldedRailResult};
use support::{close, released_rail};

const E: f64 = 210e9;
const ALPHA: f64 = 11.5e-6;

/// A rail of `area` mm² with the neutral temperature 20 °C.
fn rail(area: f64, lowest: f64, highest: f64, resistance: f64) -> WeldedRail {
    WeldedRail {
        elasticity: Pressure::new(E),
        area: Area::new(area * 1e-6),
        expansion: ThermalExpansion::new(ALPHA),
        neutral: Neutral::Given(Temperature::new(20.0)),
        lowest_temperature: Temperature::new(lowest),
        highest_temperature: Temperature::new(highest),
        resistance: Resistance::Constant {
            resistance: LineForce::new(resistance * 1e3),
        },
        rail_length: Length::new(5000.0),
    }
}

fn run(input: &WeldedRail) -> WeldedRailResult {
    calculate(input).unwrap()
}

// ------------------------------------------------------------------------------- published examples

/// A. Lau, Railway Engineering Compendium, chapter 11, with α = 1.15·10⁻⁵ 1/K and E = 210 000 N/mm².
#[test]
fn the_forces_meet_the_published_examples() {
    // 7686 mm², 25 K: 461 kN is the printed product with a rounded factor of 2.4 N/(mm²·K); exactly it is 464 kN.
    close(
        "25 K",
        run(&rail(7686.0, -5.0, 20.0, 10.0)).tensile_force.si(),
        461e3,
        0.01,
    );
    // 6297 mm², neutral at 21 °C, −30 °C to 55 °C: 771 kN tension and 514 kN compression, with the same rounding.
    let mut input = rail(6297.0, -30.0, 55.0, 10.0);
    input.neutral = Neutral::Given(Temperature::new(21.0));
    let result = run(&input);
    close("cold", result.tensile_force.si(), 771e3, 0.01);
    close("hot", result.compressive_force.si(), 514e3, 0.01);
    // 6948 mm², 40 K: 111 m at 6 kN/m and 48 m at 14 kN/m.
    close(
        "6 kN/m",
        run(&rail(6948.0, -20.0, 20.0, 6.0)).breathing_length.si(),
        111.0,
        0.01,
    );
    close(
        "14 kN/m",
        run(&rail(6948.0, -20.0, 20.0, 14.0)).breathing_length.si(),
        48.0,
        0.01,
    );
    // C. Esveld, Modern Railway Track, digital edition 4.1, fig. 7.26: 580 kN for 6000 mm² and 40 K.
    close(
        "40 K",
        run(&rail(6000.0, -20.0, 20.0, 10.0)).tensile_force.si(),
        580e3,
        1e-3,
    );
}

/// The Compendium: 100 m of rail need 8.1 mm to raise the neutral temperature from 14 °C to 21 °C. SŽ S3/2 (2024),
/// annex L: 350 m need 88.55 mm from 1 °C to 23 °C.
#[test]
fn the_neutral_temperature_after_tensioning_meets_the_published_example() {
    for (temperature, length, extension, neutral) in
        [(14.0, 100.0, 8.05e-3, 21.0), (1.0, 350.0, 88.55e-3, 23.0)]
    {
        let mut input = rail(6297.0, 0.0, 30.0, 10.0);
        input.neutral = Neutral::Tensioning {
            rail_temperature: Temperature::new(temperature),
            freed_length: Length::new(length),
            extension: Length::new(extension),
        };
        close(
            "neutral temperature",
            run(&input).neutral_temperature.si(),
            neutral,
            1e-12,
        );
    }
}

/// DOT/FRA/ORD-97/01: a rail cut at 190 kips with a resistance of 16 lb/in opens by 5.6 in and moves over 990 ft on
/// each side. The report gives the 136 lb/yd rail neither an area nor a modulus: 13.35 in² is from DOT/FRA/ORD-13/16,
/// fig. 2-10, and 210 GPa from the other sources of this file.
#[test]
fn the_gap_meets_a_published_example() {
    const POUND: f64 = 4.448_221_615_260_5;
    const INCH: f64 = 0.0254;
    let (area, elasticity) = (13.35 * INCH * INCH, E);
    let fall = 190e3 * POUND / (elasticity * area * ALPHA);
    let result = run(&rail(area * 1e6, 20.0 - fall, 20.0, 16.0 * POUND / INCH / 1e3));
    close("force", result.tensile_force.si(), 190e3 * POUND, 1e-12);
    close("gap", result.break_gap.si() / INCH, 5.6, 0.01);
    close(
        "length",
        result.breathing_length.si() / (12.0 * INCH),
        990.0,
        0.001,
    );
}

// ----------------------------------------------------------------------------------- finite elements

fn elastic_plastic(resistance: f64, displacement: f64) -> Resistance {
    Resistance::ElasticPlastic {
        resistance: LineForce::new(resistance * 1e3),
        elastic_displacement: Length::new(displacement),
    }
}

#[test]
fn the_elastic_plastic_rail_equals_finite_elements() {
    for (lowest, resistance, yield_at) in [
        (-30.0, 7.0, 2e-3),
        (-30.0, 20.0, 0.5e-3),
        (0.0, 10.0, 5e-3),
        (15.0, 10.0, 2e-3),
        (18.0, 40.0, 5e-3),
    ] {
        let mut input = rail(7670.0, lowest, 20.0, resistance);
        input.resistance = elastic_plastic(resistance, yield_at);
        let result = run(&input);
        let axial = E * 7670e-6;
        let force = result.tensile_force.si();
        let h = 0.02;
        let u = released_rail(axial, h, 20_000, resistance * 1e3, yield_at, force);
        let what = |name: &str| format!("{name}: {lowest} °C, {resistance} kN/m, {yield_at} m");
        close(&what("end movement"), result.end_movement.si(), u[0], 1e-5);
        close(&what("gap"), result.break_gap.si(), 2.0 * u[0], 1e-5);
        // 99 % of the force acts where the strain left over is 1 % of the free one.
        let reached = (0..u.len() - 1)
            .find(|&i| axial * (u[i] - u[i + 1]) / h <= 0.01 * force)
            .unwrap();
        let found = result.breathing_length.si();
        assert!(
            (found - reached as f64 * h).abs() <= 2.0 * h,
            "{}: {found} m, {} m",
            what("length"),
            reached as f64 * h
        );
    }
}

/// With a very small elastic displacement the numbers approach the constant resistance. The elastic part that is left
/// is 0.14 m long.
#[test]
fn the_constant_resistance_equals_finite_elements() {
    for (lowest, resistance) in [(-30.0, 7.0), (0.0, 15.0)] {
        let result = run(&rail(6297.0, lowest, 20.0, resistance));
        let u = released_rail(
            E * 6297e-6,
            0.02,
            10_000,
            resistance * 1e3,
            1e-7,
            result.tensile_force.si(),
        );
        close("end movement", result.end_movement.si(), u[0], 1e-3);
        let reached = u.iter().position(|&u| u < 1e-7).unwrap() as f64 * 0.02;
        assert!(
            (result.breathing_length.si() - reached).abs() < 0.2,
            "{} m, {reached} m",
            result.breathing_length.si()
        );
    }
}

#[test]
fn the_two_resistances_meet() {
    let constant = run(&rail(7670.0, -30.0, 60.0, 8.0));
    let mut input = rail(7670.0, -30.0, 60.0, 8.0);
    input.resistance = elastic_plastic(8.0, 1e-5);
    let sharp = run(&input);
    close(
        "movement",
        sharp.end_movement.si(),
        constant.end_movement.si(),
        1e-3,
    );
    close(
        "length",
        sharp.breathing_length.si(),
        constant.breathing_length.si(),
        0.02,
    );
    // The elastic part only adds: a softer track lets the rail move more.
    input.resistance = elastic_plastic(8.0, 2e-3);
    assert!(run(&input).break_gap.si() > constant.break_gap.si());
}

// ------------------------------------------------------------------------------------------- the rest

#[test]
fn cold_and_hot_are_kept_apart() {
    let cold = run(&rail(7670.0, -30.0, 20.0, 8.0));
    assert_eq!(
        (cold.compressive_force.si(), cold.compressive_stress.si()),
        (0.0, 0.0)
    );
    assert!(cold.break_gap.si() > 0.0);
    let hot = run(&rail(7670.0, 20.0, 70.0, 8.0));
    assert_eq!((hot.tensile_force.si(), hot.break_gap.si()), (0.0, 0.0));
    close(
        "the same movement both ways",
        hot.end_movement.si(),
        cold.end_movement.si(),
        1e-12,
    );
    // A rail that is colder than its neutral temperature all year is never in compression.
    let mut input = rail(7670.0, -30.0, 10.0, 8.0);
    input.neutral = Neutral::Given(Temperature::new(25.0));
    assert_eq!(run(&input).compressive_force.si(), 0.0);
}

#[test]
fn a_short_rail_is_refused_or_marked() {
    let mut input = rail(7670.0, -30.0, 20.0, 8.0);
    let length = run(&input).breathing_length.si();
    assert!(run(&input).full_break_gap);
    input.rail_length = Length::new(3.0 * length);
    assert!(!run(&input).full_break_gap);
    input.rail_length = Length::new(1.9 * length);
    let error = calculate(&input).unwrap_err()[0].to_string();
    assert!(
        error.starts_with("rail_length:") && error.contains("two breathing lengths"),
        "{error}"
    );
}

#[test]
fn input_outside_the_validity_range_is_refused() {
    let one = |change: &dyn Fn(&mut WeldedRail), expected: &str| {
        let mut input = rail(7670.0, -30.0, 60.0, 8.0);
        change(&mut input);
        let errors = calculate(&input).unwrap_err();
        assert!(
            errors.len() == 1 && errors[0].to_string().contains(expected),
            "{expected}: {errors:?}"
        );
    };
    one(&|r| r.area = Area::new(7670.0), "rail.area: 76700000 cm²");
    one(&|r| r.expansion = ThermalExpansion::new(1.2e-4), "rail.expansion");
    one(
        &|r| r.lowest_temperature = Temperature::new(61.0),
        "it is above highest_temperature",
    );
    one(
        &|r| r.highest_temperature = Temperature::new(81.0),
        "highest_temperature: 81 °C",
    );
    one(
        &|r| r.neutral = Neutral::Given(Temperature::new(f64::NAN)),
        "neutral.temperature",
    );
    one(
        &|r| {
            r.resistance = Resistance::Constant {
                resistance: LineForce::new(8.0),
            }
        },
        "resistance.resistance",
    );
    one(
        &|r| r.resistance = elastic_plastic(8.0, 0.1),
        "elastic_displacement: 100 mm",
    );
    let stretched = Neutral::Tensioning {
        rail_temperature: Temperature::new(10.0),
        freed_length: Length::new(100.0),
        extension: Length::new(0.1),
    };
    one(&|r| r.neutral = stretched, "neutral (from tensioning)");
}
