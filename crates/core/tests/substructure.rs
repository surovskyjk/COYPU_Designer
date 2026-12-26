//! Proof of the substructure methods. Tolerances: see docs/verification.md.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

mod support;

use std::f64::consts::PI;

use coypu_designer_core::error::Problem;
use coypu_designer_core::substructure::{elastic_comparison, equivalent_moduli, Layer, Method, Substructure};
use coypu_designer_core::units::{Length, Pressure, Quantity};
use support::{close, simpson};

const PLATE: f64 = 0.3;

fn input(method: Method, subgrade: f64, layers: &[(f64, f64)]) -> Substructure {
    Substructure {
        subgrade_modulus: Pressure::new(subgrade * 1e6),
        layers: layers
            .iter()
            .map(|&(h, e)| Layer {
                thickness: Length::new(h),
                modulus: Pressure::new(e * 1e6),
            })
            .collect(),
        plate_diameter: Length::new(PLATE),
        method,
    }
}

/// Equivalent moduli in MPa.
fn moduli(method: Method, subgrade: f64, layers: &[(f64, f64)]) -> Vec<f64> {
    equivalent_moduli(&input(method, subgrade, layers))
        .unwrap()
        .iter()
        .map(|e| e.si() / 1e6)
        .collect()
}

fn top(method: Method, subgrade: f64, layers: &[(f64, f64)]) -> f64 {
    *moduli(method, subgrade, layers).last().unwrap()
}

fn odemark(correction_factor: f64, poisson_ratio: f64) -> Method {
    Method::Odemark {
        correction_factor,
        poisson_ratio,
    }
}

fn elastic(poisson_ratio: f64) -> Method {
    Method::LayeredElastic { poisson_ratio }
}

/// Subgrade, thickness, modulus: the span of ordinary track beds.
fn two_layer_cases() -> Vec<(f64, f64, f64)> {
    let mut cases = Vec::new();
    for subgrade in [5.0, 15.0, 45.0] {
        for thickness in [0.1, 0.15, 0.3, 0.45, 0.6] {
            for contrast in [1.0, 1.5, 3.0, 6.0, 10.0] {
                cases.push((subgrade, thickness, subgrade * contrast));
            }
        }
    }
    cases
}

// --------------------------------------------------------------------------------------------- ivanov

/// The formula follows from the stress p/(1 + (z/D)²) below a plate, with the upper layer replaced by n·h of the
/// lower material. Here the strains of that model are added up by numbers.
fn ivanov_by_strains(subgrade: f64, thickness: f64, modulus: f64) -> f64 {
    let n = (modulus / subgrade).powf(0.4);
    let stress = |z: f64| 1.0 / (1.0 + (z / PLATE).powi(2));
    let in_layer = simpson(|z| stress(n * z) / modulus, 0.0, thickness, 2000);
    // z = 1/t maps the infinite rest of the half-space to a finite stretch.
    let below = simpson(
        |t| {
            if t > 0.0 {
                stress(1.0 / t) / (t * t)
            } else {
                PLATE * PLATE
            }
        },
        0.0,
        1.0 / (n * thickness),
        2000,
    ) / subgrade;
    let homogeneous = PLATE * PI / 2.0;
    homogeneous / (in_layer + below)
}

#[test]
fn ivanov_equals_the_sum_of_its_strains() {
    for (e0, h, e1) in two_layer_cases() {
        let expected = ivanov_by_strains(e0, h, e1);
        if expected <= e1 {
            close(
                &format!("E0 {e0}, h {h}, E1 {e1}"),
                top(Method::Ivanov, e0, &[(h, e1)]),
                expected,
                1e-9,
            );
        }
    }
}

/// Z. Hřebíček, V. Ľupták and M. Stopková (2018), MATEC Web of Conferences 235, 00007, read 0.71·60 MPa from a chart
/// for a layer of 0.40 m with 60 MPa on 16 MPa and a plate of 0.30 m. A chart is read to about 0.01.
#[test]
fn ivanov_meets_a_published_chart_reading() {
    close(
        "published example",
        top(Method::Ivanov, 16.0, &[(0.4, 60.0)]) / 60.0,
        0.71,
        0.02,
    );
}

// -------------------------------------------------------------------------------------------- odemark

/// Vertical strain times E under the centre of a unit pressure, from Boussinesq's stresses.
fn strain(z: f64, nu: f64) -> f64 {
    let d = z / (PLATE / 2.0);
    let s = (1.0 + d * d).sqrt();
    let vertical = 1.0 - (d / s).powi(3);
    let radial = 0.5 * (1.0 + 2.0 * nu - 2.0 * (1.0 + nu) * d / s + (d / s).powi(3));
    vertical - 2.0 * nu * radial
}

fn odemark_by_strains(subgrade: f64, thickness: f64, modulus: f64, f: f64, nu: f64) -> f64 {
    let equivalent = f * thickness * (modulus / subgrade).cbrt();
    let in_layer = simpson(|z| strain(z, nu), 0.0, thickness, 4000) / modulus;
    let far = 200.0;
    // Substitution z = e^t for the long tail; what lies below 200 m follows the point load, ∝ 1/z.
    let tail = strain(far, nu) * far;
    let below = simpson(|t| strain(t.exp(), nu) * t.exp(), equivalent.ln(), far.ln(), 4000) + tail;
    let surface = 2.0 * (1.0 - nu * nu) * PLATE / 2.0;
    surface / (in_layer + below / subgrade)
}

#[test]
fn odemark_equals_the_sum_of_its_strains() {
    for (e0, h, e1) in two_layer_cases() {
        for (f, nu) in [(0.9, 0.35), (1.0, 0.5), (0.8, 0.0)] {
            let expected = odemark_by_strains(e0, h, e1, f, nu);
            let found = top(odemark(f, nu), e0, &[(h, e1)]);
            close(
                &format!("E0 {e0}, h {h}, E1 {e1}, f {f}, ν {nu}"),
                found,
                expected,
                1e-6,
            );
        }
    }
}

// ------------------------------------------------------------------------------------ layered elastic

/// Burmister's closed kernel for two layers without change of volume (ν = 0.5), integrated with Simpson's rule.
fn burmister(subgrade: f64, thickness: f64, modulus: f64) -> f64 {
    let ratio = thickness / (PLATE / 2.0);
    let n = (modulus - subgrade) / (modulus + subgrade);
    let kernel = |x: f64| {
        let m = x * ratio;
        let decay = (-2.0 * m).exp();
        (1.0 + 4.0 * n * m * decay - n * n * decay * decay)
            / (1.0 - 2.0 * n * (1.0 + 2.0 * m * m) * decay + n * n * decay * decay)
    };
    let part = |x: f64| {
        if x > 0.0 {
            libm::j1(x) / x * (kernel(x) - 1.0)
        } else {
            0.5 * (kernel(0.0) - 1.0)
        }
    };
    let end = 25.0 / ratio;
    modulus / (1.0 + simpson(part, 0.0, end, 40_000))
}

#[test]
fn layered_elastic_equals_burmister_for_two_layers() {
    for (e0, h, e1) in two_layer_cases()
        .into_iter()
        .chain([(50.0, 0.2, 20.0), (100.0, 0.5, 5.0)])
    {
        let found = top(elastic(0.5), e0, &[(h, e1)]);
        close(
            &format!("E0 {e0}, h {h}, E1 {e1}"),
            found,
            burmister(e0, h, e1),
            1e-9,
        );
    }
}

/// Any number of layers: at each wave number, the constants of Love's stress function in all layers from one dense
/// system of equations for the surface and the bonds, as in Y. H. Huang, Pavement analysis and design, appendix B.
/// `layers` from the bottom up. The crate instead carries a 2 × 2 compliance through the depth.
fn stress_function(subgrade: f64, layers: &[(f64, f64)], nu: f64) -> f64 {
    let radius = PLATE / 2.0;
    let mut stack: Vec<(f64, f64)> = layers.iter().rev().copied().collect();
    stack.push((f64::INFINITY, subgrade));
    let bottoms: Vec<f64> = stack
        .iter()
        .scan(0.0, |depth, &(h, _)| {
            *depth += h;
            Some(*depth)
        })
        .collect();
    // Coefficients of the constants A, B, C, D of layer `i` at the depth `z`: normal stress, shear, u, w.
    let rows = |i: usize, z: f64, m: f64| -> [[f64; 4]; 4] {
        let above = if i == 0 { 0.0 } else { bottoms[i - 1] };
        let up = (-m * (bottoms[i] - z)).exp();
        let down = (-m * (z - above)).exp();
        let (s, c) = (m * z, (1.0 + nu) / stack[i].1);
        [
            [up, down, -(1.0 - 2.0 * nu - s) * up, (1.0 - 2.0 * nu + s) * down],
            [up, -down, (2.0 * nu + s) * up, (2.0 * nu - s) * down],
            [c * up, c * down, c * (1.0 + s) * up, -c * (1.0 - s) * down],
            [
                -c * up,
                c * down,
                c * (2.0 - 4.0 * nu - s) * up,
                c * (2.0 - 4.0 * nu + s) * down,
            ],
        ]
    };
    let count = stack.len();
    let settlement = |m: f64| -> f64 {
        // Unknowns: four per layer; A and C of the half-space are zero.
        let size = 4 * count;
        let mut matrix = vec![vec![0.0; size + 1]; size];
        let top = rows(0, 0.0, m);
        matrix[0][..4].copy_from_slice(&top[0]);
        matrix[0][size] = 1.0;
        matrix[1][..4].copy_from_slice(&top[1]);
        for i in 0..count - 1 {
            let (over, under) = (rows(i, bottoms[i], m), rows(i + 1, bottoms[i], m));
            for r in 0..4 {
                for c in 0..4 {
                    matrix[2 + 4 * i + r][4 * i + c] = over[r][c];
                    matrix[2 + 4 * i + r][4 * i + 4 + c] = -under[r][c];
                }
            }
        }
        matrix[size - 2][size - 4] = 1.0;
        matrix[size - 1][size - 2] = 1.0;
        let x = gauss(matrix);
        (0..4).map(|c| top[3][c] * x[c]).sum()
    };
    let (thickness, modulus) = stack[0];
    let alone = 2.0 * (1.0 - nu * nu) / modulus;
    let part = |x: f64| {
        if x > 0.0 {
            libm::j1(x) / x * (settlement(x / radius) - alone)
        } else {
            0.0
        }
    };
    // Stiff layers act as membranes many metres wide, so the response changes at very small x: equal steps of ln x.
    let start = 1e-6_f64;
    let first = start * 0.5 * (2.0 * (1.0 - nu * nu) / subgrade - alone);
    let end = 25.0 * radius / thickness;
    let integral = first + simpson(|t| part(t.exp()) * t.exp(), start.ln(), end.ln(), 20_000);
    2.0 * (1.0 - nu * nu) / (alone + integral)
}

/// Gaussian elimination with row pivoting on an augmented matrix.
fn gauss(mut a: Vec<Vec<f64>>) -> Vec<f64> {
    let n = a.len();
    for j in 0..n {
        let pivot = (j..n)
            .max_by(|&p, &q| a[p][j].abs().total_cmp(&a[q][j].abs()))
            .unwrap();
        a.swap(j, pivot);
        for i in j + 1..n {
            let factor = a[i][j] / a[j][j];
            for k in j..=n {
                let change = factor * a[j][k];
                a[i][k] -= change;
            }
        }
    }
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let known: f64 = (i + 1..n).map(|k| a[i][k] * x[k]).sum();
        x[i] = (a[i][n] - known) / a[i][i];
    }
    x
}

#[test]
fn layered_elastic_equals_a_stress_function_for_several_layers() {
    for (e0, layers) in [
        (10.0, vec![(0.3, 30.0), (0.2, 60.0), (0.15, 100.0)]),
        (50.0, vec![(0.2, 15.0), (0.25, 60.0), (0.3, 40.0)]),
        (8.0, vec![(0.2, 50.0), (0.2, 2000.0), (0.35, 120.0), (0.1, 60.0)]),
    ] {
        for nu in [0.0, 0.35, 0.5] {
            let found = top(elastic(nu), e0, &layers);
            close(
                &format!("{e0} {layers:?} ν {nu}"),
                found,
                stress_function(e0, &layers, nu),
                1e-7,
            );
        }
    }
}

/// Deflection factors for ν = 0.35 published in Highway Research Record 145 (1966), printed to three digits.
#[test]
fn layered_elastic_meets_published_deflection_factors() {
    let radius = PLATE / 2.0;
    for (thickness, contrast, factor) in [
        (0.625, 2.0, 0.839),
        (0.625, 10.0, 0.600),
        (1.25, 5.0, 0.494),
        (1.25, 20.0, 0.307),
        (2.5, 2.0, 0.614),
        (2.5, 10.0, 0.250),
        (5.0, 5.0, 0.279),
    ] {
        let found = 10.0 / top(elastic(0.35), 10.0, &[(thickness * radius, 10.0 * contrast)]);
        close(&format!("h/a {thickness}, E1/E2 {contrast}"), found, factor, 0.01);
    }
}

#[test]
fn layered_elastic_keeps_its_limits() {
    for nu in [0.0, 0.2, 0.35, 0.5] {
        close(
            "one material",
            top(elastic(nu), 30.0, &[(0.2, 30.0), (0.7, 30.0)]),
            30.0,
            1e-12,
        );
        let whole = top(elastic(nu), 12.0, &[(0.5, 80.0)]);
        let split = top(elastic(nu), 12.0, &[(0.13, 80.0), (0.27, 80.0), (0.1, 80.0)]);
        close("a split layer", split, whole, 1e-10);
        let thick = top(elastic(nu), 80.0, &[(5.0, 100.0)]);
        assert!(
            thick < 100.0 && thick > 99.0,
            "a thick layer hides the ground: {thick}"
        );
    }
}

// --------------------------------------------------------------------------------- all, and refusals

#[test]
fn a_better_layer_never_harms() {
    for method in [Method::Ivanov, odemark(1.0, 0.35), elastic(0.35)] {
        let base = moduli(method, 20.0, &[(0.2, 50.0), (0.2, 90.0)]);
        assert!(base[0] > 20.0 && base[1] > base[0]);
        for better in [
            moduli(method, 22.0, &[(0.2, 50.0), (0.2, 90.0)]),
            moduli(method, 20.0, &[(0.22, 50.0), (0.2, 90.0)]),
            moduli(method, 20.0, &[(0.2, 55.0), (0.2, 90.0)]),
        ] {
            assert!(better[1] > base[1], "{method:?}");
        }
    }
}

/// The corners of the validity range: the exact solution stays between the softest and the stiffest material.
#[test]
fn layered_elastic_holds_at_the_corners_of_its_range() {
    for plate_diameter in [0.1, 1.2] {
        for nu in [0.0, 0.5] {
            for e0 in [1.0, 1000.0] {
                for (h1, h2) in [(0.02, 0.02), (5.0, 0.02), (0.02, 5.0), (5.0, 5.0)] {
                    for (e1, e2) in [(1.0, 1.0), (1.0, 20_000.0), (20_000.0, 1.0), (20_000.0, 20_000.0)] {
                        let mut ground = input(elastic(nu), e0, &[(h1, e1), (h2, e2)]);
                        ground.plate_diameter = Length::new(plate_diameter);
                        let moduli = [e0, e1, e2];
                        let softest = moduli.iter().copied().fold(f64::MAX, f64::min) * (1.0 - 1e-12);
                        let stiffest = moduli.iter().copied().fold(f64::MIN, f64::max) * (1.0 + 1e-12);
                        for found in equivalent_moduli(&ground).unwrap() {
                            let found = found.si() / 1e6;
                            assert!(
                                found >= softest && found <= stiffest,
                                "{found} MPa for {ground:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}

fn refusal(input: &Substructure) -> String {
    equivalent_moduli(input).unwrap_err()[0].to_string()
}

#[test]
fn input_outside_the_validity_range_is_refused() {
    let message = refusal(&input(Method::Ivanov, 0.5, &[(0.2, 50.0)]));
    assert!(
        message.starts_with("subgrade_modulus: 0.5 MPa is outside the valid range 1 to 1000 MPa"),
        "{message}"
    );
    assert!(refusal(&input(Method::Ivanov, 10.0, &[(0.7, 50.0)])).contains("plate diameters thick"));
    assert!(refusal(&input(Method::Ivanov, 10.0, &[(0.6, 11.0), (0.3, 5.0)])).contains("layered_elastic"));
    assert!(refusal(&input(odemark(0.9, 0.3), 100.0, &[(0.2, 50.0)])).contains("does not hold"));
    assert!(refusal(&input(odemark(0.7, 0.3), 10.0, &[(0.2, 50.0)])).contains("correction_factor"));
    assert!(refusal(&input(elastic(0.51), 10.0, &[(0.2, 50.0)])).contains("poisson_ratio"));
    assert!(refusal(&input(Method::Ivanov, 10.0, &[])).contains("0 layers given"));
    assert!(refusal(&input(Method::Ivanov, 10.0, &[(0.05, 10.0); 21])).contains("21 layers given"));
    let several = equivalent_moduli(&input(Method::Ivanov, f64::NAN, &[(0.0, f64::INFINITY)])).unwrap_err();
    assert_eq!(several.len(), 3);
    assert!(several
        .iter()
        .all(|error| matches!(error.problem, Problem::OutOfRange { .. })));
}

/// How far the two approximate methods lie from the exact elastic solution. The bounds are stated in
/// docs/verification.md, so a change of either side shows here.
#[test]
fn the_distance_of_the_approximations_is_as_documented() {
    let span = |method: Method, cases: &[(f64, Vec<(f64, f64)>)]| {
        let mut span = (f64::MAX, f64::MIN);
        for (e0, layers) in cases {
            let ground = input(method, *e0, layers);
            let Ok(found) = equivalent_moduli(&ground) else {
                continue;
            };
            let exact = elastic_comparison(&ground).unwrap();
            let off = *found.last().unwrap() / *exact.last().unwrap() - 1.0;
            span = (span.0.min(off), span.1.max(off));
        }
        span
    };
    let within = |(low, high): (f64, f64), (least, greatest): (f64, f64)| {
        assert!(
            low >= least && high <= greatest,
            "{low:.4} to {high:.4}, documented {least} to {greatest}"
        );
        assert!(
            low < least + 0.02 && high > greatest - 0.02,
            "the documented bounds are too wide: {low:.4} to {high:.4}"
        );
    };
    let two: Vec<_> = two_layer_cases()
        .into_iter()
        .map(|(e0, h, e1)| (e0, vec![(h, e1)]))
        .collect();
    within(span(odemark(1.0, 0.35), &two), (-0.01, 0.10));
    within(span(odemark(0.9, 0.35), &two), (-0.04, 0.02));
    within(span(Method::Ivanov, &two), (-0.03, 0.22));

    let mut several = Vec::new();
    for e0 in [8.0, 15.0, 20.0] {
        several.push((e0, vec![(0.3, 30.0), (0.2, 60.0), (0.15, 100.0)]));
        several.push((e0, vec![(0.15, 40.0), (0.25, 60.0), (0.3, 100.0)]));
        several.push((e0, vec![(0.4, 20.0), (0.4, 60.0), (0.2, 120.0)]));
        several.push((e0, vec![(0.2, 50.0), (0.2, 70.0), (0.35, 150.0)]));
    }
    within(span(odemark(0.9, 0.35), &several), (0.04, 0.52));
    within(span(Method::Ivanov, &several), (0.06, 0.61));
}
