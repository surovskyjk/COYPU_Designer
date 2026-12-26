//! Proof of the track calculation. Tolerances: see docs/verification.md.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

mod support;

use std::f64::consts::PI;

use coypu_designer_core::dynamic::Dynamic;
use coypu_designer_core::track::{calculate, Foundation, Rail, Track, TrackResult, Wheel};
use coypu_designer_core::under_ballast::Method;
use coypu_designer_core::units::*;
use support::{beam, close, simpson, Support};

/// The rail and the support of the worked example in the Railway Engineering Compendium, chapter 1.
fn track(wheels: &[(f64, f64)]) -> Track {
    Track {
        rail: Rail {
            elasticity: Pressure::new(210e9),
            second_moment: SecondMoment::new(2346e-8),
            section_modulus_foot: SectionModulus::new(312.9e-6),
            section_modulus_head: None,
        },
        sleeper_spacing: Length::new(0.6),
        contact_width: Length::new(0.27),
        contact_length: Length::new(0.31),
        rail_distance: Length::new(1.5),
        foundation: Foundation::SupportStiffness(Stiffness::new(12e6)),
        ballast_thickness: Length::new(0.35),
        under_ballast: Method::LoadSpread {
            angle: Angle::new(PI / 4.0),
        },
        wheels: wheels
            .iter()
            .map(|&(x, q)| Wheel {
                position: Length::new(x),
                load: Force::new(q * 1e3),
            })
            .collect(),
        dynamic: Dynamic::Given {
            rail: 1.0,
            ballast: 1.0,
        },
    }
}

fn run(input: &Track) -> TrackResult {
    calculate(input).unwrap()
}

// ------------------------------------------------------------------------------- published examples

/// Railway Engineering Compendium, chapter 1: 100 kN on a rail of 2346 cm⁴ and 312.9 cm³, supports of 12 kN/mm every
/// 600 mm, 837 cm² per half sleeper. Printed: Λ 996.31 mm, 79.6 N/mm², 30.1 kN, 0.360 N/mm².
#[test]
fn one_wheel_meets_the_published_example() {
    let result = run(&track(&[(0.0, 100.0)]));
    close(
        "characteristic length",
        result.characteristic_length.si(),
        0.996_31,
        1e-5,
    );
    close("foot stress", result.foot_stress.si(), 79.6e6, 1e-3);
    close("sleeper load", result.sleeper_load.si(), 30.1e3, 1e-3);
    close("contact pressure", result.contact_pressure.si(), 0.360e6, 1e-3);
}

/// The same source, with φ = 0.2: factors 1.857 and 1.571 at 120 km/h, 1.60 at 20 km/h; 147.8 N/mm², 0.565 N/mm².
#[test]
fn the_dynamic_factor_meets_the_published_example() {
    let mut input = track(&[(0.0, 100.0)]);
    let at = |kmh: f64| Dynamic::Eisenmann {
        speed: Speed::new(kmh / 3.6),
        track_condition: 0.2,
        certainty_rail: 3.0,
        certainty_ballast: 2.0,
    };
    input.dynamic = at(120.0);
    let fast = run(&input);
    close("rail factor", fast.factors.rail, 1.857, 5e-4);
    close("ballast factor", fast.factors.ballast, 1.571, 5e-4);
    close("foot stress", fast.foot_stress.si(), 147.8e6, 1e-3);
    close("contact pressure", fast.contact_pressure.si(), 0.565e6, 2e-3);
    input.dynamic = at(20.0);
    close("slow", run(&input).factors.rail, 1.6, 1e-12);
    input.dynamic = at(60.0);
    close(
        "where the two formulas meet",
        run(&input).factors.rail,
        1.6,
        1e-12,
    );
}

/// The same source, two wheels of 140 kN on Λ = 0.80 m, 375.5 cm³: 24.8 kNm at 2.0 m and 34.8 kNm at 0.40 m.
#[test]
fn two_wheels_meet_the_published_example() {
    for (distance, moment, stress) in [(2.0, 24.8e3, 66.0e6), (0.4, 34.8e3, 92.7e6)] {
        let mut input = track(&[(0.0, 140.0), (distance, 140.0)]);
        input.rail.section_modulus_foot = SectionModulus::new(375.5e-6);
        let bending = 210e9 * 2346e-8;
        input.foundation = Foundation::TrackModulus(TrackModulus::new(4.0 * bending / 0.8_f64.powi(4)));
        let result = run(&input);
        close("moment", result.sagging_moment.value.si(), moment, 2e-3);
        close("stress", result.foot_stress.si(), stress, 2e-3);
    }
}

// ----------------------------------------------------------------------------------- finite elements

fn finite_elements(input: &Track, support: Support, h: f64, margin: f64) -> (f64, f64, f64, f64) {
    let first = input
        .wheels
        .iter()
        .map(|w| w.position.si())
        .fold(f64::MAX, f64::min);
    let last = input
        .wheels
        .iter()
        .map(|w| w.position.si())
        .fold(f64::MIN, f64::max);
    let elements = ((last - first + 2.0 * margin) / h).round() as usize;
    let node = |x: f64| ((x - first + margin) / h).round() as usize;
    let forces: Vec<_> = input
        .wheels
        .iter()
        .map(|w| (node(w.position.si()), w.load.si()))
        .collect();
    let bending = input.rail.elasticity.si() * input.rail.second_moment.si();
    let result = beam(bending, h, elements, support, &forces);
    let greatest = |v: &[f64]| v.iter().copied().fold(f64::MIN, f64::max);
    let least = |v: &[f64]| v.iter().copied().fold(f64::MAX, f64::min);
    (
        greatest(&result.deflection),
        -least(&result.deflection),
        greatest(&result.moment),
        -least(&result.moment),
    )
}

fn wheel_groups() -> Vec<Vec<(f64, f64)>> {
    vec![
        vec![(0.0, 112.5)],
        vec![(0.0, 112.5), (1.8, 112.5)],
        vec![(0.0, 100.0), (2.6, 80.0), (14.0, 112.5), (15.8, 112.5)],
        vec![(0.0, 125.0), (1.75, 125.0), (3.5, 125.0)],
    ]
}

#[test]
fn the_beam_equals_finite_elements() {
    for modulus in [8e6, 20e6, 90e6] {
        for wheels in wheel_groups() {
            let mut input = track(&wheels);
            input.foundation = Foundation::TrackModulus(TrackModulus::new(modulus));
            let result = run(&input);
            let (deflection, uplift, sagging, hogging) =
                finite_elements(&input, Support::Continuous(modulus), 0.01, 20.0);
            let what = |name: &str| format!("{name}, k {modulus}, {wheels:?}");
            close(
                &what("deflection"),
                result.deflection.value.si(),
                deflection,
                1e-5,
            );
            close(&what("uplift"), result.uplift.value.si(), uplift, 1e-4);
            close(&what("sagging"), result.sagging_moment.value.si(), sagging, 1e-5);
            close(&what("hogging"), result.hogging_moment.value.si(), hogging, 1e-4);
        }
    }
}

/// What the evenly spread support leaves out: the same rail on separate springs. The moment is understated where the
/// wheel stands midway between two sleepers, and overstated above a sleeper.
#[test]
fn the_distance_from_separate_supports_is_as_documented() {
    let spacing = 0.6;
    for (ratio, understated, overstated) in [
        (0.6_f64, 0.033, 0.07),
        (0.8, 0.06, 0.13),
        (0.999_999, 0.095, 0.225),
    ] {
        let modulus = 4.0 * 210e9 * 2346e-8 / (spacing / ratio).powi(4);
        let mut input = track(&[(0.0, 100.0)]);
        input.foundation = Foundation::TrackModulus(TrackModulus::new(modulus));
        let result = run(&input);
        // The wheel stands 24 m from the end: over a sleeper, or 0.3 m from the next one.
        let distance = |offset: usize| {
            let support = Support::Springs {
                stiffness: modulus * spacing,
                every: 60,
                offset,
            };
            let (deflection, _, sagging, _) = finite_elements(&input, support, 0.01, 24.0);
            (
                result.deflection.value.si() / deflection - 1.0,
                result.sagging_moment.value.si() / sagging - 1.0,
            )
        };
        let ((over_w, over_m), (between_w, between_m)) = (distance(0), distance(30));
        assert!(
            over_w.abs() < 0.02 && between_w.abs() < 0.02,
            "{ratio}: {over_w} {between_w}"
        );
        assert!(
            over_m > 0.0 && over_m < overstated && over_m > 0.9 * overstated,
            "{ratio}: {over_m}"
        );
        assert!(
            between_m < 0.0 && -between_m < understated && -between_m > 0.9 * understated,
            "{ratio}: {between_m}"
        );
    }
}

// --------------------------------------------------------------------------------- closed-form limits

#[test]
fn the_wheels_are_carried_by_the_sleepers() {
    // One wheel: S = Q·a/(2Λ), M = Q·Λ/4, w = Q/(2kΛ).
    let input = track(&[(3.0, 100.0)]);
    let result = run(&input);
    let length = result.characteristic_length.si();
    close(
        "sleeper load",
        result.sleeper_load.si(),
        100e3 * 0.6 / (2.0 * length),
        1e-12,
    );
    close(
        "moment",
        result.sagging_moment.value.si(),
        100e3 * length / 4.0,
        1e-12,
    );
    close(
        "deflection",
        result.deflection.value.si(),
        100e3 / (2.0 * 20e6 * length),
        1e-12,
    );
    close("place", result.deflection.position.si(), 3.0, 1e-12);
    // The hogging moment beside one wheel is e^(−π/2) of the sagging one; the uplift is e^(−π) of the deflection.
    close(
        "hogging",
        result.hogging_moment.value.si(),
        25e3 * length * (-PI / 2.0).exp(),
        1e-10,
    );
    close(
        "uplift",
        result.uplift.value.si(),
        result.deflection.value.si() * (-PI).exp(),
        1e-10,
    );
}

#[test]
fn the_order_and_origin_of_the_wheels_do_not_matter() {
    let a = run(&track(&[(0.0, 100.0), (1.8, 90.0), (9.0, 110.0)]));
    let b = run(&track(&[(509.0, 110.0), (500.0, 100.0), (501.8, 90.0)]));
    close(
        "deflection",
        a.deflection.value.si(),
        b.deflection.value.si(),
        1e-10,
    );
    close(
        "moment",
        a.sagging_moment.value.si(),
        b.sagging_moment.value.si(),
        1e-10,
    );
    close(
        "place",
        a.deflection.position.si() + 500.0,
        b.deflection.position.si(),
        1e-6,
    );
}

#[test]
fn the_three_ways_to_give_the_elasticity_agree() {
    let by_support = run(&track(&[(0.0, 100.0)]));
    let mut input = track(&[(0.0, 100.0)]);
    input.foundation = Foundation::TrackModulus(TrackModulus::new(20e6));
    close(
        "track modulus",
        run(&input).deflection.value.si(),
        by_support.deflection.value.si(),
        1e-12,
    );
    input.foundation = Foundation::BeddingModulus(BeddingModulus::new(12e6 / (0.27 * 0.31)));
    close(
        "bedding modulus",
        run(&input).deflection.value.si(),
        by_support.deflection.value.si(),
        1e-12,
    );
}

// ------------------------------------------------------------------------------ pressure under the ballast

/// Boussinesq's point load, added up over the areas under the sleepers.
fn point_loads(input: &Track, result: &TrackResult) -> f64 {
    let (b, l, s) = (
        input.contact_width.si(),
        input.contact_length.si(),
        input.rail_distance.si(),
    );
    let (a, z, length) = (
        input.sleeper_spacing.si(),
        input.ballast_thickness.si(),
        result.characteristic_length.si(),
    );
    let mut sum = 0.0;
    for j in -10..=10 {
        let x = f64::from(j) * a;
        let load: f64 = input
            .wheels
            .iter()
            .map(|w| {
                let xi = (result.deflection.position.si() + x - w.position.si()).abs() / length;
                w.load.si() * a / (2.0 * length) * (-xi).exp() * (xi.cos() + xi.sin())
            })
            .sum();
        let pressure = load.max(0.0) * result.factors.ballast / (b * l);
        for y in [0.0, s] {
            let inner = |v: f64| {
                simpson(
                    |u| 3.0 * z.powi(3) / (2.0 * PI * (u * u + v * v + z * z).powf(2.5)),
                    x - b / 2.0,
                    x + b / 2.0,
                    60,
                )
            };
            sum += pressure * simpson(inner, y - l / 2.0, y + l / 2.0, 60);
        }
    }
    sum
}

#[test]
fn boussinesq_equals_the_sum_of_point_loads() {
    for (thickness, length) in [(0.15, 0.31), (0.35, 0.95), (0.8, 1.2)] {
        for wheels in wheel_groups() {
            let mut input = track(&wheels);
            input.ballast_thickness = Length::new(thickness);
            input.contact_length = Length::new(length);
            input.under_ballast = Method::Boussinesq;
            input.dynamic = Dynamic::Given {
                rail: 1.8,
                ballast: 1.4,
            };
            let result = run(&input);
            let found = result.pressure_under_ballast.si();
            close(
                &format!("{thickness} m, {wheels:?}"),
                found,
                point_loads(&input, &result),
                1e-6,
            );
        }
    }
}

#[test]
fn the_load_spread_keeps_the_equilibrium() {
    let mut input = track(&[(0.0, 100.0)]);
    let pressure = |input: &Track| {
        let result = run(input);
        (result.sleeper_load.si(), result.pressure_under_ballast.si())
    };
    // Apart: 2h·tan 45° = 0.2 m on each side of 0.27 m × 0.31 m.
    input.ballast_thickness = Length::new(0.1);
    let (load, found) = pressure(&input);
    close("apart", found, load / (0.47 * 0.51), 1e-12);
    // The sleepers overlap: the spacing carries the load.
    input.ballast_thickness = Length::new(0.3);
    let (load, found) = pressure(&input);
    close("sleepers overlap", found, load / (0.6 * 0.91), 1e-12);
    // The rails overlap as well: both loads on the length from edge to edge, 1.5 m + 1.6 m.
    input.contact_length = Length::new(1.0);
    let (load, found) = pressure(&input);
    close("rails overlap", found, 2.0 * load / (0.6 * 3.1), 1e-12);
}

// ------------------------------------------------------------------------------------------- refusals

fn refusals(change: impl Fn(&mut Track)) -> Vec<String> {
    let mut input = track(&[(0.0, 100.0)]);
    change(&mut input);
    calculate(&input)
        .unwrap_err()
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn input_outside_the_validity_range_is_refused() {
    let one = |change: &dyn Fn(&mut Track), expected: &str| {
        let messages = refusals(change);
        assert!(
            messages.len() == 1 && messages[0].contains(expected),
            "{expected}: {messages:?}"
        );
    };
    one(&|t| t.wheels.clear(), "0 wheels given");
    one(
        &|t| t.wheels[0].load = Force::new(100.0),
        "wheels[0].load: 0.1 kN is outside the valid range 1 to 250 kN",
    );
    one(
        &|t| t.wheels[0].position = Length::new(f64::NAN),
        "wheels[0].position",
    );
    one(
        &|t| t.rail.elasticity = Pressure::new(210e6),
        "rail.elasticity: 0.21 GPa",
    );
    one(&|t| t.contact_length = Length::new(0.1), "contact_length");
    one(
        &|t| {
            t.under_ballast = Method::LoadSpread {
                angle: Angle::new(1.0),
            }
        },
        "under_ballast.angle",
    );
    one(
        &|t| t.foundation = Foundation::SupportStiffness(Stiffness::new(12e3)),
        "track modulus): 0.02 MN/m²",
    );
    one(
        &|t| t.foundation = Foundation::SupportStiffness(Stiffness::new(200e6)),
        "times the characteristic length",
    );
    one(
        &|t| {
            t.dynamic = Dynamic::Eisenmann {
                speed: Speed::new(250.0 / 3.6),
                track_condition: 0.2,
                certainty_rail: 3.0,
                certainty_ballast: 2.0,
            }
        },
        "km/h is outside the valid range 0 to 200 km/h",
    );
}
