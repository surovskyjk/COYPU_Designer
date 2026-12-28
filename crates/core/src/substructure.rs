//! Equivalent deformation modulus on top of each layer of the substructure, from the subgrade up.
//!
//! The equivalent modulus is that of the homogeneous half-space which settles as much as the layered ground under
//! the same load plate.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::elastic::{self, ElasticLayer};
use crate::error::{finish, InputError, ValidRange, OWN_BOUND};
use crate::formula::functions::{atan, cbrt, pow, sqrt, FRAC_2_PI};
use crate::formula::{formulas, Law, Numeric, Symbol};
use crate::method::Method as MethodInfo;
use crate::trace::{Content, Index, Off, Recorder, Trace, Traced};
use crate::units::{Kind, Length, Pressure, Quantity};

formulas! {
    /// Radius of the load plate
    plate_radius: r = |
        D: Length = "diameter of the load plate",
    | -> Length { D / 2.0 }

    /// Equivalent thickness of the layer, in the material below it
    equivalent_thickness: h_e = |
        h: Length = "thickness of the layer",
        f: f64 = "correction factor",
        E_1: Pressure = "modulus of the layer",
        E_0: Pressure = "equivalent modulus below the layer",
    | -> Length { h * (f * cbrt(E_1 / E_0)) }

    /// Settlement below a depth, as a multiple of p·r/E
    settlement_below: s = |
        z: Length = "depth",
        r: Length = "radius of the load plate",
        nu: f64 = "Poisson's ratio",
    | -> f64 {
        (1.0 + nu)
            * (1.0 / sqrt(1.0 + (z / r) * (z / r))
                + (1.0 - 2.0 * nu) / (sqrt(1.0 + (z / r) * (z / r)) + z / r))
    }

    /// Equivalent modulus on top of the layer
    odemark_modulus: E_e = |
        E_0: Pressure = "equivalent modulus below the layer",
        E_1: Pressure = "modulus of the layer",
        s_0: f64 = "settlement of the whole half-space",
        s_h: f64 = "settlement below the thickness of the layer",
        s_e: f64 = "settlement below the equivalent thickness",
    | -> Pressure { E_0 * (s_0 / ((s_0 - s_h) * (E_0 / E_1) + s_e)) }

    /// Ratio of the thicknesses in the two materials
    ivanov_ratio: n = |
        E_1: Pressure = "modulus of the layer",
        E_0: Pressure = "equivalent modulus below the layer",
    | -> f64 { pow(E_1 / E_0, 1.0 / 2.5) }

    /// Equivalent modulus on top of the layer
    ivanov_modulus: E_e = |
        E_0: Pressure = "equivalent modulus below the layer",
        n: f64 = "ratio of the thicknesses in the two materials",
        h: Length = "thickness of the layer",
        D: Length = "diameter of the load plate",
    | -> Pressure { E_0 / (1.0 - (1.0 - pow(n, -3.5)) * (atan(n * (h / D)) * FRAC_2_PI)) }

    /// Equivalent modulus on top of the layer
    elastic_modulus: E_e = |
        E_1: Pressure = "modulus of the layer",
        nu: f64 = "Poisson's ratio",
        Delta: f64 = "further settlement through everything below the layer",
    | -> Pressure { E_1 * (2.0 * (1.0 - nu * nu)) / (2.0 * (1.0 - nu * nu) + Delta) }
}

/// The part of the settlement that only the whole stack of layers explains.
pub static FURTHER_SETTLEMENT: Numeric = Numeric {
    result: Symbol {
        name: "Delta",
        meaning: "further settlement through everything below the layer",
        kind: Kind::Number,
    },
    how: "The settlement of the surface is an integral over all wave numbers of the load, from the equations of elasticity \
          for every layer. It is worked out by numbers. This is the part beyond the settlement that the top layer's \
          material alone would show, as a multiple of p·r/E_1.",
};

/// Odemark's method of equivalent thickness.
pub const ODEMARK: MethodInfo = MethodInfo {
    id: "odemark",
    title: "Method of equivalent thickness (Odemark, with Boussinesq's settlements)",
    laws: &[
        Law::Formula(&plate_radius::FORMULA),
        Law::Formula(&equivalent_thickness::FORMULA),
        Law::Formula(&settlement_below::FORMULA),
        Law::Formula(&odemark_modulus::FORMULA),
    ],
    remark: "s_0, s_h and s_e are the settlement s below the depths 0, h and h_e.",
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
    laws: &[
        Law::Formula(&ivanov_ratio::FORMULA),
        Law::Formula(&ivanov_modulus::FORMULA),
    ],
    remark: "",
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
    laws: &[
        Law::Formula(&plate_radius::FORMULA),
        Law::Numeric(&FURTHER_SETTLEMENT),
        Law::Formula(&elastic_modulus::FORMULA),
    ],
    remark: "",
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
        errors.push(InputError::invalid(
            "layers_from_bottom",
            "{} layers given; 1 to {} are accepted",
            &[input.layers.len().to_string(), MAX_LAYERS.to_string()],
        ));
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
    calculate_with(input, &mut Off)
}

/// Calculates the layers and records every step.
///
/// # Errors
///
/// As [`equivalent_moduli`].
pub fn trace(input: &Substructure) -> Result<(Vec<Pressure>, Trace), Vec<InputError>> {
    let mut trace = Trace::default();
    calculate_with(input, &mut trace).map(|result| (result, trace))
}

/// What the steps of a method need for every layer.
#[derive(Clone, Copy)]
enum Common {
    Odemark {
        factor: Traced<f64>,
        poisson: Traced<f64>,
        radius: Traced<Length>,
        /// The settlement below the depth 0.
        whole: Traced<f64>,
    },
    Ivanov {
        diameter: Traced<Length>,
    },
    LayeredElastic {
        poisson: Traced<f64>,
        radius: Traced<Length>,
    },
}

const POISSON: (&str, &str, &str) = ("nu", "Poisson's ratio of all layers", "method.poisson_ratio");

impl Common {
    fn new<R: Recorder>(input: &Substructure, r: &mut R) -> Self {
        let diameter = r.input(
            "D",
            "diameter of the load plate",
            "plate_diameter",
            input.plate_diameter,
        );
        match input.method {
            Method::Odemark {
                correction_factor,
                poisson_ratio,
            } => {
                let factor = r.input(
                    "f",
                    "correction factor",
                    "method.correction_factor",
                    correction_factor,
                );
                let poisson = r.input(POISSON.0, POISSON.1, POISSON.2, poisson_ratio);
                let radius = plate_radius::step(r, diameter);
                let surface = r.name("z", "depth of the surface", Length::new(0.0), || Content::Fixed);
                let whole = settlement_below::step(r, surface, radius, poisson);
                Self::Odemark {
                    factor,
                    poisson,
                    radius,
                    whole: r.call(whole, "s_0", "settlement of the whole half-space"),
                }
            }
            Method::Ivanov => Self::Ivanov { diameter },
            Method::LayeredElastic { poisson_ratio } => {
                let poisson = r.input(POISSON.0, POISSON.1, POISSON.2, poisson_ratio);
                let radius = plate_radius::step(r, diameter);
                Self::LayeredElastic { poisson, radius }
            }
        }
    }
}

fn calculate_with<R: Recorder>(input: &Substructure, r: &mut R) -> Result<Vec<Pressure>, Vec<InputError>> {
    check(input)?;
    let common = Common::new(input, r);
    let subgrade = r.input(
        "E_s",
        "modulus of the subgrade",
        "subgrade_modulus",
        input.subgrade_modulus,
    );
    let mut results = Vec::with_capacity(input.layers.len());
    let mut stack: Vec<ElasticLayer> = Vec::with_capacity(input.layers.len());
    let mut nodes = Vec::from([subgrade.node]);
    let mut below = subgrade;
    for (i, layer) in input.layers.iter().enumerate() {
        r.at(Index::Layer(i));
        let thickness = r.input(
            "h",
            "thickness of the layer",
            "layers_from_bottom[].thickness",
            layer.thickness,
        );
        let modulus = r.input(
            "E",
            "modulus of the layer",
            "layers_from_bottom[].modulus",
            layer.modulus,
        );
        let on_top = match common {
            Common::Odemark {
                factor,
                poisson,
                radius,
                whole,
            } => {
                not_softer(i, layer, below.value, "odemark")?;
                let equivalent = equivalent_thickness::step(r, thickness, factor, modulus, below);
                let under_layer = settlement_below::step(r, thickness, radius, poisson);
                let under_layer = r.call(under_layer, "s_h", "settlement below the thickness of the layer");
                let under_equivalent = settlement_below::step(r, equivalent, radius, poisson);
                let under_equivalent = r.call(
                    under_equivalent,
                    "s_e",
                    "settlement below the equivalent thickness",
                );
                odemark_modulus::step(r, below, modulus, whole, under_layer, under_equivalent)
            }
            Common::Ivanov { diameter } => {
                not_softer(i, layer, below.value, "ivanov")?;
                let ratio = ivanov_ratio::step(r, modulus, below);
                let on_top = ivanov_modulus::step(r, below, ratio, thickness, diameter);
                ivanov_holds(i, on_top.value, layer, input.plate_diameter)?;
                on_top
            }
            Common::LayeredElastic { poisson, radius } => {
                stack.push(ElasticLayer {
                    thickness: layer.thickness.si(),
                    modulus: layer.modulus.si(),
                });
                nodes.extend([thickness.node, modulus.node]);
                let further = elastic::further_settlement(
                    subgrade.value.si(),
                    &stack,
                    poisson.value,
                    radius.value.si(),
                );
                let further = r.record(further, || Content::Numeric {
                    numeric: &FURTHER_SETTLEMENT,
                    from: nodes.iter().copied().chain([poisson.node, radius.node]).collect(),
                });
                elastic_modulus::step(r, modulus, poisson, further)
            }
        };
        r.result("equivalent_modulus", on_top);
        results.push(on_top.value);
        below = on_top;
    }
    Ok(results)
}

fn not_softer(i: usize, layer: &Layer, below: Pressure, method: &str) -> Result<(), Vec<InputError>> {
    if layer.modulus >= below {
        return Ok(());
    }
    Err(Vec::from([InputError::invalid(
        format!("layers_from_bottom[{i}].modulus"),
        "{} MPa is below the equivalent modulus of {} MPa under the layer, where {} does not hold; layered_elastic \
         accepts such a layer",
        &[in_mpa(layer.modulus), in_mpa(below), method.to_string()],
    )]))
}

fn in_mpa(pressure: Pressure) -> String {
    format!("{:.1}", pressure.si() / 1e6)
}

/// Refuses a layer for which Ivanov's formula does not hold.
fn ivanov_holds(i: usize, on_top: Pressure, layer: &Layer, diameter: Length) -> Result<(), Vec<InputError>> {
    let refuse = |text, values: &[String]| {
        let field = format!("layers_from_bottom[{i}].thickness");
        Err(Vec::from([InputError::invalid(field, text, values)]))
    };
    let ratio = layer.thickness / diameter;
    if ratio > IVANOV_MAX_THICKNESS_RATIO * (1.0 + 1e-12) {
        return refuse(
            "the layer is {} plate diameters thick; ivanov holds up to {}. Use layered_elastic or odemark",
            &[format!("{ratio:.2}"), IVANOV_MAX_THICKNESS_RATIO.to_string()],
        );
    }
    if on_top.si() > layer.modulus.si() * (1.0 + 1e-12) {
        return refuse(
            "ivanov gives {} MPa, more than the layer's own {} MPa, so it does not hold for this thick a layer. Use \
             layered_elastic or odemark",
            &[in_mpa(on_top), in_mpa(layer.modulus)],
        );
    }
    Ok(())
}
