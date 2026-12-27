//! Equivalent deformation modulus on top of each layer of the substructure, from the subgrade up.
//!
//! The equivalent modulus is that of the homogeneous half-space which settles as much as the layered ground under
//! the same load plate.

use alloc::format;
use alloc::vec::Vec;

use crate::elastic::{self, ElasticLayer};
use crate::error::{finish, InputError, ValidRange, OWN_BOUND};
use crate::method::Method as MethodInfo;
use crate::units::{Length, Pressure, Quantity};

/// Odemark's method of equivalent thickness.
pub const ODEMARK: MethodInfo = MethodInfo {
    id: "odemark",
    title: "Method of equivalent thickness (Odemark, with Boussinesq's settlements)",
    formula: "h_e = f·h·(E1/E0)^(1/3); E_e = 2(1−ν²)·p·a / (w1 + w0), where w1 is the settlement of a half-space \
              of modulus E1 between the depths 0 and h, and w0 that of a half-space of modulus E0 below the depth \
              h_e. Settlement below the depth z under the centre of a uniform load p on a circle of radius a: \
              w(z) = (1+ν)·p·a/E·[1/√(1+(z/a)²) + (1−2ν)·(√(1+(z/a)²) − z/a)]. Units: E, p in Pa; h, a, z, w in \
              m; f, ν without unit.",
    source: "Equivalent thickness: C. Esveld, Modern Railway Track, digital edition 4.1, eq. (5.84), with f = 0.9; \
             B. Indraratna, W. Salim and C. Rujikiatkamjorn (2011), Advanced Rail Geotechnology – Ballasted \
             Track, eq. (2.31), without a factor. The step from the thickness to the modulus is derived here from \
             the settlement of a half-space (docs/verification.md)",
    validity: "Linear elasticity, one Poisson's ratio for all layers, bonded layers. Refused where a layer is \
               softer than the equivalent modulus below it. An approximation that takes everything below a layer as \
               one homogeneous half-space: several layers can overstate the modulus against layered_elastic.",
};

/// The arctangent formula of SŽ S4, known by the names of Ivanov and DORNII.
pub const IVANOV: MethodInfo = MethodInfo {
    id: "ivanov",
    title: "Arctangent formula for two layers, applied from the bottom up (Ivanov, DORNII method)",
    formula: "n = (E1/E0)^(1/2.5); E_e = E0 / [1 − (2/π)·(1 − n^(−3.5))·arctan(n·h/D)]. Units: E in Pa; h and \
              the plate diameter D in m; n without unit.",
    source: "SŽ S4 (2025), Železniční spodek, annex 6, art. 12, for D = 0.30 m and without the name of an author. \
             The name and any other D: O. Plášek, P. Frantík and N. Svobodová (2020), Track bed design and \
             evaluation methods, CETRA 2020. The bound of h/D: J. Mandula (2010), Contribution to modelling of \
             sleeper bed, CETRA 2010, whose chart ends at a layer of 0.6 m",
    validity: "Two-layer steps with h/D ≤ 2 and each layer at least as stiff as the equivalent modulus below it. \
               For thick layers the formula rises above the modulus of the layer itself; such a result is refused. \
               As with odemark, several layers can overstate the modulus against layered_elastic.",
};

/// The exact elastic solution for a layered half-space.
pub const LAYERED_ELASTIC: MethodInfo = MethodInfo {
    id: "layered_elastic",
    title: "Exact linear-elastic solution of the layered half-space (Burmister's problem)",
    formula: "E_e = 2(1−ν²)·p·a / w, where w is the settlement under the centre of a uniform load p on a circle \
              of radius a, from the Hankel transform of the equations of elasticity with full bond between the \
              layers. Units: E, p in Pa; a, w in m; ν without unit.",
    source: "The model of elastic layers with full bond on a half-space: D. Li, J. Hyslip, T. Sussmann and S. \
             Chrismer (2016), Railway Geotechnics, section 4.1.4. The solution is derived here from the equations \
             of elasticity and proven in the tests (docs/verification.md)",
    validity: "Linear elasticity, one Poisson's ratio for all layers, bonded layers of unlimited width. Layers \
               may be softer or stiffer than those below.",
};

/// Greatest number of layers.
pub const MAX_LAYERS: usize = 20;

/// Accepted modulus of the subgrade.
pub const SUBGRADE_MODULUS: ValidRange = ValidRange {
    unit: "MPa",
    si_per_unit: 1e6,
    min: 1.0,
    max: 1000.0,
    reason: OWN_BOUND,
};
/// Accepted modulus of a layer.
pub const LAYER_MODULUS: ValidRange = ValidRange {
    unit: "MPa",
    si_per_unit: 1e6,
    min: 1.0,
    max: 20_000.0,
    reason: OWN_BOUND,
};
/// Accepted thickness of a layer.
pub const LAYER_THICKNESS: ValidRange = ValidRange {
    unit: "m",
    si_per_unit: 1.0,
    min: 0.02,
    max: 5.0,
    reason: OWN_BOUND,
};
/// Accepted diameter of the load plate.
pub const PLATE_DIAMETER: ValidRange = ValidRange {
    unit: "m",
    si_per_unit: 1.0,
    min: 0.1,
    max: 1.2,
    reason: OWN_BOUND,
};
/// Accepted Poisson's ratio.
pub const POISSON_RATIO: ValidRange = ValidRange {
    unit: "",
    si_per_unit: 1.0,
    min: 0.0,
    max: 0.5,
    reason: "elastic material that is not auxetic",
};
/// Accepted correction factor of Odemark's method.
pub const CORRECTION_FACTOR: ValidRange = ValidRange {
    unit: "",
    si_per_unit: 1.0,
    min: 0.8,
    max: 1.0,
    reason:
        "around the factors in the sources: 0.83 and 0.9 in EN 16432-2, 0.9 in Esveld, 1.0 without a factor",
};
/// Greatest thickness over plate diameter for Ivanov's formula: the chart in Mandula (2010) ends at a layer of 0.6 m,
/// which is two plates of 0.30 m.
pub const IVANOV_MAX_THICKNESS_RATIO: f64 = 2.0;

/// One layer above the subgrade.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    /// Thickness after compaction.
    pub thickness: Length,
    /// Modulus of deformation of the layer's own material.
    pub modulus: Pressure,
}

/// The method and what only it needs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Method {
    /// See [`ODEMARK`].
    Odemark {
        /// The factor `f` on the equivalent thickness: 0.9 in Esveld, 1.0 without correction.
        correction_factor: f64,
        /// Poisson's ratio of all layers.
        poisson_ratio: f64,
    },
    /// See [`IVANOV`].
    Ivanov,
    /// See [`LAYERED_ELASTIC`].
    LayeredElastic {
        /// Poisson's ratio of all layers.
        poisson_ratio: f64,
    },
}

impl Method {
    /// The description of the method.
    #[must_use]
    pub const fn info(&self) -> &'static MethodInfo {
        match self {
            Self::Odemark { .. } => &ODEMARK,
            Self::Ivanov => &IVANOV,
            Self::LayeredElastic { .. } => &LAYERED_ELASTIC,
        }
    }
}

/// The input.
#[derive(Clone, Debug, PartialEq)]
pub struct Substructure {
    /// Modulus of deformation of the subgrade.
    pub subgrade_modulus: Pressure,
    /// The layers from the bottom up.
    pub layers: Vec<Layer>,
    /// Diameter of the load plate that the moduli refer to.
    pub plate_diameter: Length,
    /// The method.
    pub method: Method,
}

fn check(input: &Substructure) -> Result<(), Vec<InputError>> {
    let mut errors = Vec::new();
    SUBGRADE_MODULUS.check("subgrade_modulus", input.subgrade_modulus, &mut errors);
    PLATE_DIAMETER.check("plate_diameter", input.plate_diameter, &mut errors);
    if input.layers.is_empty() || input.layers.len() > MAX_LAYERS {
        let problem = format!(
            "{} layers given; 1 to {MAX_LAYERS} are accepted",
            input.layers.len()
        );
        errors.push(InputError::invalid("layers_from_bottom", problem));
    }
    for (i, layer) in input.layers.iter().enumerate() {
        LAYER_THICKNESS.check(
            &format!("layers_from_bottom[{i}].thickness"),
            layer.thickness,
            &mut errors,
        );
        LAYER_MODULUS.check(
            &format!("layers_from_bottom[{i}].modulus"),
            layer.modulus,
            &mut errors,
        );
    }
    match input.method {
        Method::Odemark {
            correction_factor,
            poisson_ratio,
        } => {
            CORRECTION_FACTOR.check_si("method.correction_factor", correction_factor, &mut errors);
            POISSON_RATIO.check_si("method.poisson_ratio", poisson_ratio, &mut errors);
        }
        Method::LayeredElastic { poisson_ratio } => {
            POISSON_RATIO.check_si("method.poisson_ratio", poisson_ratio, &mut errors);
        }
        Method::Ivanov => {}
    }
    finish(errors)
}

/// Poisson's ratio for the comparison where the method itself has none.
pub const COMPARISON_POISSON_RATIO: f64 = 0.35;

/// The same ground by the exact elastic solution, to show how far an approximate method lies from it. The steps
/// from the bottom up treat what is below each layer as one homogeneous half-space; with several layers that
/// overstates the modulus.
///
/// # Errors
///
/// As [`equivalent_moduli`].
pub fn elastic_comparison(input: &Substructure) -> Result<Vec<Pressure>, Vec<InputError>> {
    let poisson_ratio = match input.method {
        Method::Odemark { poisson_ratio, .. } | Method::LayeredElastic { poisson_ratio } => poisson_ratio,
        Method::Ivanov => COMPARISON_POISSON_RATIO,
    };
    equivalent_moduli(&Substructure {
        method: Method::LayeredElastic { poisson_ratio },
        ..input.clone()
    })
}

/// Equivalent modulus on top of each layer, in the order of the input.
///
/// # Errors
///
/// Every field outside its validity range, or the first layer for which the method does not hold.
pub fn equivalent_moduli(input: &Substructure) -> Result<Vec<Pressure>, Vec<InputError>> {
    check(input)?;
    let mut results = Vec::with_capacity(input.layers.len());
    let mut below = input.subgrade_modulus;
    for (i, layer) in input.layers.iter().enumerate() {
        let on_top = match input.method {
            Method::Odemark {
                correction_factor,
                poisson_ratio,
            } => {
                not_softer(i, layer, below, "odemark")?;
                odemark(
                    below,
                    layer,
                    input.plate_diameter / 2.0,
                    correction_factor,
                    poisson_ratio,
                )
            }
            Method::Ivanov => {
                not_softer(i, layer, below, "ivanov")?;
                ivanov_checked(i, below, layer, input.plate_diameter)?
            }
            Method::LayeredElastic { poisson_ratio } => {
                let stack: Vec<ElasticLayer> = input
                    .layers
                    .iter()
                    .take(i + 1)
                    .map(|l| ElasticLayer {
                        thickness: l.thickness.si(),
                        modulus: l.modulus.si(),
                    })
                    .collect();
                let radius = (input.plate_diameter / 2.0).si();
                let subgrade = input.subgrade_modulus.si();
                Pressure::new(elastic::equivalent_modulus(
                    subgrade,
                    &stack,
                    poisson_ratio,
                    radius,
                ))
            }
        };
        results.push(on_top);
        below = on_top;
    }
    Ok(results)
}

fn not_softer(i: usize, layer: &Layer, below: Pressure, method: &str) -> Result<(), Vec<InputError>> {
    if layer.modulus >= below {
        return Ok(());
    }
    let problem = format!(
        "{:.1} MPa is below the equivalent modulus of {:.1} MPa under the layer, where {method} does not hold; \
         layered_elastic accepts such a layer",
        layer.modulus.si() / 1e6,
        below.si() / 1e6
    );
    Err(Vec::from([InputError::invalid(
        format!("layers_from_bottom[{i}].modulus"),
        problem,
    )]))
}

/// Settlement below the depth `z` under the centre of the load, divided by `p·a/E`.
fn settlement_below(z: Length, radius: Length, poisson: f64) -> f64 {
    let depth = z / radius;
    let root = libm::sqrt(1.0 + depth * depth);
    // √(1+d²) − d, written without a difference of nearly equal numbers.
    (1.0 + poisson) * (1.0 / root + (1.0 - 2.0 * poisson) / (root + depth))
}

fn odemark(below: Pressure, layer: &Layer, radius: Length, factor: f64, poisson: f64) -> Pressure {
    let equivalent_thickness = layer.thickness * (factor * libm::cbrt(layer.modulus / below));
    let surface = Length::new(0.0);
    let whole = settlement_below(surface, radius, poisson);
    let in_layer = whole - settlement_below(layer.thickness, radius, poisson);
    let under_layer = settlement_below(equivalent_thickness, radius, poisson);
    below * (whole / (in_layer * (below / layer.modulus) + under_layer))
}

fn ivanov(below: Pressure, layer: &Layer, diameter: Length) -> Pressure {
    let n = libm::pow(layer.modulus / below, 1.0 / 2.5);
    let spread = libm::atan(n * (layer.thickness / diameter)) * core::f64::consts::FRAC_2_PI;
    below / (1.0 - (1.0 - libm::pow(n, -3.5)) * spread)
}

fn ivanov_checked(
    i: usize,
    below: Pressure,
    layer: &Layer,
    diameter: Length,
) -> Result<Pressure, Vec<InputError>> {
    let refuse = |problem| {
        Err(Vec::from([InputError::invalid(
            format!("layers_from_bottom[{i}].thickness"),
            problem,
        )]))
    };
    let ratio = layer.thickness / diameter;
    if ratio > IVANOV_MAX_THICKNESS_RATIO * (1.0 + 1e-12) {
        return refuse(format!(
            "the layer is {ratio:.2} plate diameters thick; ivanov holds up to {IVANOV_MAX_THICKNESS_RATIO}. \
             Use layered_elastic or odemark"
        ));
    }
    let on_top = ivanov(below, layer, diameter);
    if on_top.si() > layer.modulus.si() * (1.0 + 1e-12) {
        return refuse(format!(
            "ivanov gives {:.1} MPa, more than the layer's own {:.1} MPa, so it does not hold for this thick a \
             layer. Use layered_elastic or odemark",
            on_top.si() / 1e6,
            layer.modulus.si() / 1e6
        ));
    }
    Ok(on_top)
}
