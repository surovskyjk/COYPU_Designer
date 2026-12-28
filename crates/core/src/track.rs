//! The rail as a beam on an elastic foundation under several wheels: deflection, bending stress, load of the
//! sleeper, and pressures under the sleeper and under the ballast.

use alloc::format;
use alloc::string::ToString;
use alloc::vec::Vec;

use crate::dynamic::{Dynamic, Factors};
use crate::error::{finish, InputError, ValidRange, OWN_BOUND};
use crate::formula::functions::{abs, cos, exp, fourth_root, not_negative, sin};
use crate::formula::{formulas, Law, Numeric, Sum, Symbol};
use crate::method::Method as MethodInfo;
use crate::numeric::{greatest, Extreme};
use crate::trace::{Adding, Content, Index, Off, Recorder, Trace, Traced};
use crate::under_ballast::{self, Geometry};
use crate::units::{
    BeddingModulus, Force, Kind, Length, Moment, Pressure, Quantity, SecondMoment, SectionModulus, Stiffness,
    TrackModulus,
};

formulas! {
    /// Track modulus for one rail, from the stiffness of a support
    modulus_from_stiffness: k = |
        c: Stiffness = "stiffness of one support of one rail",
        a: Length = "sleeper spacing",
    | -> TrackModulus { c / a }

    /// Track modulus for one rail, from the bedding modulus
    modulus_from_bedding: k = |
        C: BeddingModulus = "bedding modulus under the sleeper",
        b: Length = "width of the loaded area, along the track",
        l: Length = "length of the loaded area, across the track",
        a: Length = "sleeper spacing",
    | -> TrackModulus { C * (b * l) / a }

    /// Characteristic length of the rail on its support
    characteristic_length: Lambda = |
        E: Pressure = "modulus of elasticity of the rail",
        I: SecondMoment = "second moment of area of the rail",
        k: TrackModulus = "track modulus for one rail",
    | -> Length { Length::new(fourth_root(4.0 * (E * I).si() / k.si())) }

    /// Distance from a wheel, in characteristic lengths
    relative_distance: xi = |
        x: Length = "place along the rail",
        X: Length = "position of the wheel",
        Lambda: Length = "characteristic length",
    | -> f64 { abs((x.si() - X.si()) / Lambda.si()) }

    /// Share of a wheel in the deflection, by its distance
    deflection_share: eta = |
        xi: f64 = "distance from the wheel, in characteristic lengths",
    | -> f64 { exp(-xi) * (cos(xi) + sin(xi)) }

    /// Share of a wheel in the bending moment, by its distance
    moment_share: mu = |
        xi: f64 = "distance from the wheel, in characteristic lengths",
    | -> f64 { exp(-xi) * (cos(xi) - sin(xi)) }

    /// Load of a wheel, weighted by its share in the deflection
    wheel_in_deflection: F = |
        Q: Force = "load of the wheel",
        D_r: f64 = "dynamic factor for the rail and the sleeper",
        eta: f64 = "share of the wheel in the deflection",
    | -> Force { Q * D_r * eta }

    /// Deflection of the rail
    rail_deflection: w = |
        F: Force = "loads of the wheels, weighted by their shares",
        k: TrackModulus = "track modulus for one rail",
        Lambda: Length = "characteristic length",
    | -> Length { F / (k * Lambda * 2.0) }

    /// Part of a wheel in the bending moment
    wheel_in_moment: M = |
        Q: Force = "load of the wheel",
        D_r: f64 = "dynamic factor for the rail and the sleeper",
        Lambda: Length = "characteristic length",
        mu: f64 = "share of the wheel in the bending moment",
    | -> Moment { Q * D_r * Lambda * (mu / 4.0) }

    /// Uplift of the rail
    rail_uplift: u = |
        w: Length = "deflection of the rail, negative where it rises",
    | -> Length { not_negative(-w) }

    /// Bending moment with tension in the rail head
    hogging_moment: M_h = |
        M: Moment = "bending moment, negative with tension in the head",
    | -> Moment { not_negative(-M) }

    /// Bending stress in the rail
    rail_stress: sigma = |
        M: Moment = "bending moment",
        W: SectionModulus = "section modulus",
    | -> Pressure { M / W }

    /// Load of a sleeper from one rail
    sleeper_load: S = |
        k: TrackModulus = "track modulus for one rail",
        a: Length = "sleeper spacing",
        w: Length = "deflection of the rail above the sleeper",
    | -> Force { k * a * w }

    /// Pressure between the sleeper and the ballast
    contact_pressure: q = |
        S: Force = "load of the sleeper from one rail",
        D_b: f64 = "dynamic factor for the pressure on the ballast",
        D_r: f64 = "dynamic factor for the rail and the sleeper",
        b: Length = "width of the loaded area, along the track",
        l: Length = "length of the loaded area, across the track",
    | -> Pressure { S * (D_b / D_r) / (b * l) }

    /// Load of the sleeper for the pressure under the ballast
    load_on_formation: S_f = |
        S: Force = "load of the sleeper from one rail",
        D_f: f64 = "dynamic factor for the pressure under the ballast",
        D_r: f64 = "dynamic factor for the rail and the sleeper",
    | -> Force { S * (D_f / D_r) }

    /// Load of a sleeper in the row, zero where the rail rises
    load_in_row: S_f = |
        k: TrackModulus = "track modulus for one rail",
        a: Length = "sleeper spacing",
        w: Length = "deflection of the rail above the sleeper",
        D_f: f64 = "dynamic factor for the pressure under the ballast",
        D_r: f64 = "dynamic factor for the rail and the sleeper",
    | -> Force { not_negative(k * a * w * (D_f / D_r)) }

    /// Place of a sleeper in the row
    place_in_row: x = |
        x_w: Length = "place of the most loaded sleeper",
        a: Length = "sleeper spacing",
        j: f64 = "number of the sleeper, counted from the most loaded one",
    | -> Length { x_w + a * j }
}

/// The loads of the wheels, weighted by their shares in the deflection.
pub static LOADS_IN_DEFLECTION: Sum = Sum {
    result: Symbol {
        name: "F",
        meaning: "loads of the wheels, weighted by their shares",
        kind: Kind::Force,
    },
    term: &wheel_in_deflection::FORMULA,
};

/// The bending moment of all wheels.
pub static BENDING_MOMENT: Sum = Sum {
    result: Symbol {
        name: "M",
        meaning: "bending moment of the rail",
        kind: Kind::Moment,
    },
    term: &wheel_in_moment::FORMULA,
};

/// The place of a greatest value.
pub static PLACE: Numeric = Numeric {
    result: Symbol {
        name: "x",
        meaning: "place of the greatest value",
        kind: Kind::Length,
    },
    how: "The place is found by a search along the rail, up to eight characteristic lengths beyond the outer wheels.",
};

/// The beam on an elastic foundation.
pub const ZIMMERMANN: MethodInfo = MethodInfo {
    id: "zimmermann",
    title: "Infinite beam on an elastic foundation (Winkler, Zimmermann)",
    laws: &[
        Law::Formula(&modulus_from_stiffness::FORMULA),
        Law::Formula(&modulus_from_bedding::FORMULA),
        Law::Formula(&characteristic_length::FORMULA),
        Law::Formula(&relative_distance::FORMULA),
        Law::Formula(&deflection_share::FORMULA),
        Law::Formula(&moment_share::FORMULA),
        Law::Numeric(&PLACE),
        Law::Sum(&LOADS_IN_DEFLECTION),
        Law::Formula(&rail_deflection::FORMULA),
        Law::Formula(&rail_uplift::FORMULA),
        Law::Sum(&BENDING_MOMENT),
        Law::Formula(&hogging_moment::FORMULA),
        Law::Formula(&rail_stress::FORMULA),
        Law::Formula(&sleeper_load::FORMULA),
        Law::Formula(&contact_pressure::FORMULA),
    ],
    remark: "The track modulus is k as given, or it follows from the stiffness c of one support or from the bedding \
             modulus C.",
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
            &[],
        ));
    }
    if input.contact_length > input.rail_distance {
        e.push(InputError::invalid(
            "contact_length",
            "the loaded areas of the two rails would overlap: longer than rail_distance",
            &[],
        ));
    }
    under_ballast::BALLAST_THICKNESS.check("ballast_thickness", input.ballast_thickness, e);
    if let under_ballast::Method::LoadSpread { angle } = input.under_ballast {
        under_ballast::SPREAD_ANGLE.check("under_ballast.angle", angle, e);
    }
    if input.wheels.is_empty() || input.wheels.len() > MAX_WHEELS {
        e.push(InputError::invalid(
            "wheels",
            "{} wheels given; 1 to {} are accepted",
            &[input.wheels.len().to_string(), MAX_WHEELS.to_string()],
        ));
    }
    for (i, wheel) in input.wheels.iter().enumerate() {
        WHEEL_POSITION.check(&format!("wheels[{i}].position"), wheel.position, e);
        WHEEL_LOAD.check(&format!("wheels[{i}].load"), wheel.load, e);
    }
    input.dynamic.check(e);
    finish(errors)
}

/// The rail on its support under the wheels, as the formulas need it.
struct Beam {
    /// Position and load of each wheel.
    wheels: Vec<(Traced<Length>, Traced<Force>)>,
    spacing: Traced<Length>,
    contact_width: Traced<Length>,
    contact_length: Traced<Length>,
    modulus: Traced<TrackModulus>,
    length: Traced<Length>,
    factor: Traced<f64>,
}

/// The index of a wheel for a value at `place`.
fn wheel_at(place: Index, wheel: usize) -> Index {
    match place {
        Index::Sleeper(j) => Index::SleeperWheel(j, wheel),
        _ => Index::Wheel(wheel),
    }
}

impl Beam {
    /// The beam with its track modulus and characteristic length, both inside their validity range.
    fn new<R: Recorder>(input: &Track, factor: Traced<f64>, r: &mut R) -> Result<Self, Vec<InputError>> {
        let spacing = r.input("a", "sleeper spacing", "sleeper_spacing", input.sleeper_spacing);
        let contact_width = r.input(
            "b",
            "width of the loaded area, along the track",
            "contact_width",
            input.contact_width,
        );
        let contact_length = r.input(
            "l",
            "length of the loaded area, across the track",
            "contact_length",
            input.contact_length,
        );
        let modulus = match input.foundation {
            Foundation::TrackModulus(k) => {
                r.input("k", "track modulus for one rail", "foundation.modulus", k)
            }
            Foundation::SupportStiffness(c) => {
                let c = r.input(
                    "c",
                    "stiffness of one support of one rail",
                    "foundation.stiffness",
                    c,
                );
                modulus_from_stiffness::step(r, c, spacing)
            }
            Foundation::BeddingModulus(c) => {
                let c = r.input("C", "bedding modulus under the sleeper", "foundation.modulus", c);
                modulus_from_bedding::step(r, c, contact_width, contact_length, spacing)
            }
        };
        let mut errors = Vec::new();
        TRACK_MODULUS.check("foundation (as track modulus)", modulus.value, &mut errors);
        finish(errors)?;

        let elasticity = r.input(
            "E",
            "modulus of elasticity of the rail",
            "rail.elasticity",
            input.rail.elasticity,
        );
        let second_moment = r.input(
            "I",
            "second moment of area of the rail",
            "rail.second_moment",
            input.rail.second_moment,
        );
        let length = characteristic_length::step(r, elasticity, second_moment, modulus);
        let ratio = input.sleeper_spacing / length.value;
        if ratio > MAX_SPACING_RATIO {
            return Err(Vec::from([InputError::invalid(
                "sleeper_spacing",
                "the spacing is {} times the characteristic length of {} m; evenly spread support holds up to {}",
                &[
                    format!("{ratio:.2}"),
                    format!("{:.3}", length.value.si()),
                    format!("{MAX_SPACING_RATIO:.1}"),
                ],
            )]));
        }
        let mut wheels = Vec::with_capacity(input.wheels.len());
        for (i, wheel) in input.wheels.iter().enumerate() {
            r.at(Index::Wheel(i));
            wheels.push((
                r.input("X", "position of the wheel", "wheels[].position", wheel.position),
                r.input("Q", "load of the wheel", "wheels[].load", wheel.load),
            ));
        }
        r.at(Index::Whole);
        Ok(Self {
            wheels,
            spacing,
            contact_width,
            contact_length,
            modulus,
            length,
            factor,
        })
    }

    /// The deflection at `x`, for the sleeper or the whole that `place` names.
    fn deflection<R: Recorder>(&self, r: &mut R, x: Traced<Length>, place: Index) -> Traced<Length> {
        let mut loads = Adding::new(&LOADS_IN_DEFLECTION);
        for (i, &(position, load)) in self.wheels.iter().enumerate() {
            r.at(wheel_at(place, i));
            let xi = relative_distance::step(r, x, position, self.length);
            let share = deflection_share::step(r, xi);
            let term = wheel_in_deflection::step(r, load, self.factor, share);
            loads.add(r, term);
        }
        r.at(place);
        let loads = loads.done(r);
        rail_deflection::step(r, loads, self.modulus, self.length)
    }

    /// The bending moment at `x`.
    fn moment<R: Recorder>(&self, r: &mut R, x: Traced<Length>) -> Traced<Moment> {
        let mut moment = Adding::new(&BENDING_MOMENT);
        for (i, &(position, load)) in self.wheels.iter().enumerate() {
            r.at(Index::Wheel(i));
            let xi = relative_distance::step(r, x, position, self.length);
            let share = moment_share::step(r, xi);
            let term = wheel_in_moment::step(r, load, self.factor, self.length, share);
            moment.add(r, term);
        }
        r.at(Index::Whole);
        moment.done(r)
    }

    /// The place where `f` is greatest.
    fn search<R: Recorder>(
        &self,
        r: &mut R,
        name: &'static str,
        meaning: &'static str,
        f: impl Fn(Traced<Length>) -> f64,
    ) -> Traced<Length> {
        let mut places: Vec<f64> = self.wheels.iter().map(|(x, _)| x.value.si()).collect();
        places.sort_by(f64::total_cmp);
        let at = |x: f64| Traced {
            value: Length::new(x),
            node: 0,
        };
        let nothing = Extreme { at: 0.0, value: 0.0 };
        let found = greatest(&|x| f(at(x)), &places, self.length.value.si()).unwrap_or(nothing);
        let from = self.length.node;
        let place = r.record(Length::new(found.at), || Content::Numeric {
            numeric: &PLACE,
            from: Vec::from([from]),
        });
        r.call(place, name, meaning)
    }
}

/// Calculates the track.
///
/// # Errors
///
/// Every field outside its validity range.
pub fn calculate(input: &Track) -> Result<TrackResult, Vec<InputError>> {
    calculate_with(input, &mut Off)
}

/// Calculates the track and records every step.
///
/// # Errors
///
/// As [`calculate`].
pub fn trace(input: &Track) -> Result<(TrackResult, Trace), Vec<InputError>> {
    let mut trace = Trace::default();
    calculate_with(input, &mut trace).map(|result| (result, trace))
}

fn calculate_with<R: Recorder>(input: &Track, r: &mut R) -> Result<TrackResult, Vec<InputError>> {
    check(input)?;
    let factors = input.dynamic.factors(r);
    r.result("dynamic_factor_rail", factors.rail);
    r.result("dynamic_factor_ballast", factors.ballast);
    r.result("dynamic_factor_formation", factors.formation);
    let beam = Beam::new(input, factors.rail, r)?;
    r.result("track_modulus", beam.modulus);
    r.result("characteristic_length", beam.length);

    let deflection_at = |x| beam.deflection(&mut Off, x, Index::Whole).value.si();
    let moment_at = |x| beam.moment(&mut Off, x).value.si();

    let deflection_place = beam.search(r, "x_w", "place of the greatest deflection", deflection_at);
    let deflection = beam.deflection(r, deflection_place, Index::Whole);
    r.result("rail_deflection", deflection);

    let uplift_place = beam.search(r, "x_u", "place of the greatest uplift", |x| -deflection_at(x));
    let lowest = beam.deflection(r, uplift_place, Index::Whole);
    let lowest = r.call(
        lowest,
        "w_u",
        "deflection at that place, negative where the rail rises",
    );
    let uplift = rail_uplift::step(r, lowest);
    r.result("rail_uplift", uplift);

    let sagging_place = beam.search(
        r,
        "x_f",
        "place of the greatest moment with tension in the foot",
        moment_at,
    );
    let sagging = beam.moment(r, sagging_place);
    let sagging = r.call(sagging, "M_f", "greatest bending moment with tension in the foot");
    r.result("rail_moment_sagging", sagging);

    let hogging_place = beam.search(
        r,
        "x_h",
        "place of the greatest moment with tension in the head",
        |x| -moment_at(x),
    );
    let least = beam.moment(r, hogging_place);
    let least = r.call(
        least,
        "M_x",
        "bending moment at that place, negative with tension in the head",
    );
    let hogging = hogging_moment::step(r, least);
    r.result("rail_moment_hogging", hogging);

    let foot = r.input(
        "W_f",
        "section modulus of the rail foot",
        "rail.section_modulus_foot",
        input.rail.section_modulus_foot,
    );
    let foot_stress = rail_stress::step(r, sagging, foot);
    let foot_stress = r.call(foot_stress, "sigma_f", "bending stress in the rail foot");
    r.result("rail_foot_stress", foot_stress);
    let head_stress = input.rail.section_modulus_head.map(|head| {
        let head = r.input(
            "W_h",
            "section modulus of the rail head",
            "rail.section_modulus_head",
            head,
        );
        let greater = if sagging.value > hogging.value {
            sagging.value
        } else {
            hogging.value
        };
        let greater = r.name("M_max", "greater of the two moments", greater, || {
            Content::Greatest {
                of: Vec::from([sagging.node, hogging.node]),
            }
        });
        let stress = rail_stress::step(r, greater, head);
        let stress = r.call(stress, "sigma_h", "bending stress in the rail head");
        r.result("rail_head_stress", stress);
        stress.value
    });

    let sleeper = sleeper_load::step(r, beam.modulus, beam.spacing, deflection);
    r.result("sleeper_load", sleeper);
    let contact = contact_pressure::step(
        r,
        sleeper,
        factors.ballast,
        factors.rail,
        beam.contact_width,
        beam.contact_length,
    );
    r.result("contact_pressure", contact);

    let geometry = Geometry {
        contact_width: beam.contact_width,
        contact_length: beam.contact_length,
        sleeper_spacing: beam.spacing,
        rail_distance: r.input(
            "s",
            "distance between the middles of the two rails",
            "rail_distance",
            input.rail_distance,
        ),
        ballast_thickness: r.input(
            "h",
            "thickness of the ballast under the sleeper",
            "ballast_thickness",
            input.ballast_thickness,
        ),
    };
    let under_ballast = match input.under_ballast {
        under_ballast::Method::LoadSpread { angle } => {
            let load = load_on_formation::step(r, sleeper, factors.formation, factors.rail);
            under_ballast::load_spread(r, load, &geometry, angle)
        }
        under_ballast::Method::Boussinesq => {
            let load_of = |r: &mut R, j: Traced<f64>, place: Index| {
                let x = place_in_row::step(r, deflection_place, beam.spacing, j);
                let w = beam.deflection(r, x, place);
                load_in_row::step(r, beam.modulus, beam.spacing, w, factors.formation, factors.rail)
            };
            under_ballast::boussinesq(r, load_of, &geometry)
        }
    };
    r.result("pressure_under_ballast", under_ballast);

    Ok(TrackResult {
        characteristic_length: beam.length.value,
        track_modulus: beam.modulus.value,
        factors: Factors {
            rail: factors.rail.value,
            ballast: factors.ballast.value,
            formation: factors.formation.value,
        },
        deflection: At {
            value: deflection.value,
            position: deflection_place.value,
        },
        uplift: At {
            value: uplift.value,
            position: uplift_place.value,
        },
        sagging_moment: At {
            value: sagging.value,
            position: sagging_place.value,
        },
        hogging_moment: At {
            value: hogging.value,
            position: hogging_place.value,
        },
        foot_stress: foot_stress.value,
        head_stress,
        sleeper_load: sleeper.value,
        contact_pressure: contact.value,
        pressure_under_ballast: under_ballast.value,
    })
}
