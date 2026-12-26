//! Exact linear-elastic settlement of a layered half-space under a uniform circular load.
//!
//! The Hankel transform turns the axially symmetric equations of elasticity into a system of four ordinary
//! differential equations over the depth, for each wave number k. With the depth scaled by k, and tractions
//! scaled by k times the layer's own modulus, the system matrix depends on Poisson's ratio alone. The compliance
//! of the surface (the displacements for given tractions, a 2 × 2 matrix) is carried from the half-space at the
//! bottom to the top in steps of k·depth ≤ 1, which keeps every step well conditioned.

use alloc::vec::Vec;

use crate::numeric::gauss_panel;

type M2 = [[f64; 2]; 2];

fn mul(a: &M2, b: &M2) -> M2 {
    let mut c = [[0.0; 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
            c[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j];
        }
    }
    c
}

fn add(a: &M2, b: &M2) -> M2 {
    [
        [a[0][0] + b[0][0], a[0][1] + b[0][1]],
        [a[1][0] + b[1][0], a[1][1] + b[1][1]],
    ]
}

fn scale(a: &M2, s: f64) -> M2 {
    [[a[0][0] * s, a[0][1] * s], [a[1][0] * s, a[1][1] * s]]
}

fn inverse(a: &M2) -> M2 {
    let d = a[0][0] * a[1][1] - a[0][1] * a[1][0];
    [[a[1][1] / d, -a[0][1] / d], [-a[1][0] / d, a[0][0] / d]]
}

/// A 4 × 4 matrix in four blocks: displacements (radial, vertical) first, tractions (shear, normal) second.
struct Blocks {
    uu: M2,
    ut: M2,
    tu: M2,
    tt: M2,
}

/// The system matrix `A` in `d(state)/d(k·depth) = A · state`, for the modulus 1.
fn system(poisson: f64) -> Blocks {
    let c = poisson / (1.0 - poisson);
    Blocks {
        uu: [[0.0, 1.0], [-c, 0.0]],
        ut: [
            [2.0 * (1.0 + poisson), 0.0],
            [0.0, (1.0 + poisson) * (1.0 - 2.0 * poisson) / (1.0 - poisson)],
        ],
        tu: [[1.0 / (1.0 - poisson * poisson), 0.0], [0.0, 0.0]],
        tt: [[0.0, c], [-1.0, 0.0]],
    }
}

/// `exp(-A · depth)` by its power series, for `depth ≤ 1`.
fn upwards(a: &Blocks, depth: f64) -> Blocks {
    let identity = [[1.0, 0.0], [0.0, 1.0]];
    let zero = [[0.0; 2]; 2];
    let mut sum = Blocks {
        uu: identity,
        ut: zero,
        tu: zero,
        tt: identity,
    };
    let mut term = Blocks {
        uu: identity,
        ut: zero,
        tu: zero,
        tt: identity,
    };
    // The norm of A is below 4 for every Poisson's ratio up to 0.5, so 4^40 / 40! < 2e-24 ends the series.
    for n in 1..=40 {
        let s = -depth / f64::from(n);
        term = Blocks {
            uu: scale(&add(&mul(&term.uu, &a.uu), &mul(&term.ut, &a.tu)), s),
            ut: scale(&add(&mul(&term.uu, &a.ut), &mul(&term.ut, &a.tt)), s),
            tu: scale(&add(&mul(&term.tu, &a.uu), &mul(&term.tt, &a.tu)), s),
            tt: scale(&add(&mul(&term.tu, &a.ut), &mul(&term.tt, &a.tt)), s),
        };
        sum = Blocks {
            uu: add(&sum.uu, &term.uu),
            ut: add(&sum.ut, &term.ut),
            tu: add(&sum.tu, &term.tu),
            tt: add(&sum.tt, &term.tt),
        };
    }
    sum
}

/// Compliance of a homogeneous half-space of modulus 1.
fn half_space(poisson: f64) -> M2 {
    let direct = -2.0 * (1.0 - poisson * poisson);
    let cross = (1.0 + poisson) * (1.0 - 2.0 * poisson);
    [[direct, cross], [cross, direct]]
}

/// Beyond this k·thickness a layer hides everything below it: e⁻⁴⁴ is 8e-20.
const HIDDEN: f64 = 22.0;

/// One elastic layer: thickness and modulus in consistent units.
#[derive(Clone, Copy)]
pub(crate) struct ElasticLayer {
    pub thickness: f64,
    pub modulus: f64,
}

/// Settlement of the surface for a unit pressure at wave number `k`, times the modulus of the top layer.
fn surface_response(subgrade: f64, layers: &[ElasticLayer], poisson: f64, a: &Blocks, k: f64) -> f64 {
    let homogeneous = half_space(poisson);
    let mut compliance = homogeneous;
    let mut below = subgrade;
    for layer in layers {
        let depth = k * layer.thickness;
        if depth >= HIDDEN {
            compliance = homogeneous;
        } else {
            compliance = scale(&compliance, layer.modulus / below);
            let steps = libm::ceil(depth).max(1.0);
            let p = upwards(a, depth / steps);
            let mut done = 0.0;
            while done < steps {
                let displacements = add(&mul(&p.uu, &compliance), &p.ut);
                let tractions = add(&mul(&p.tu, &compliance), &p.tt);
                compliance = mul(&displacements, &inverse(&tractions));
                done += 1.0;
            }
        }
        below = layer.modulus;
    }
    -compliance[1][1]
}

/// The modulus of the homogeneous half-space that settles as much as the layered one, under the centre of a
/// uniform load on a circle of the given radius. `layers` run from the bottom up, bonded to each other.
pub(crate) fn equivalent_modulus(subgrade: f64, layers: &[ElasticLayer], poisson: f64, radius: f64) -> f64 {
    let Some(top) = layers.last() else {
        return subgrade;
    };
    let a = system(poisson);
    let alone = 2.0 * (1.0 - poisson * poisson);
    // settlement = p·a / E_top · ∫ J1(x)/x · response(x/a) dx, and ∫ J1(x)/x dx = 1 takes the top layer's own part.
    let integrand =
        |x: f64| libm::j1(x) / x * (surface_response(subgrade, layers, poisson, &a, x / radius) - alone);
    // A layer much stiffer than the ground spreads the load as a membrane, over up to its thickness times the ratio
    // of the moduli.
    let widest: f64 = layers
        .iter()
        .map(|layer| layer.thickness * (layer.modulus / subgrade).max(1.0))
        .sum();
    let end = HIDDEN * radius / top.thickness;
    // Panels double from that scale up to 2, a third of the period of J1.
    let mut panels: Vec<(f64, f64)> = Vec::new();
    let mut from = 0.0;
    let mut width = (0.05 * radius / widest).min(2.0);
    while from < end {
        let to = (from + width).min(end);
        panels.push((from, to));
        from = to;
        width = (2.0 * width).min(2.0);
    }
    let difference: f64 = panels
        .iter()
        .map(|&(from, to)| gauss_panel(&integrand, from, to))
        .sum();
    top.modulus * alone / (alone + difference)
}
