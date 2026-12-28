//! Vertical pressure on the formation, under the ballast.

use crate::error::{ValidRange, OWN_BOUND};
use crate::formula::functions::{atan, smaller, sqrt, tan, PI};
use crate::formula::{formulas, Law, Sum, Symbol};
use crate::method::Method as MethodInfo;
use crate::trace::{Adding, Content, Index, Recorder, Traced};
use crate::units::{Angle, Force, Kind, Length, Pressure, Quantity};

formulas! {
    /// Width of the spread area along the track, at most the sleeper spacing
    spread_along: B = |
        b: Length = "width of the loaded area, along the track",
        h: Length = "thickness of the ballast under the sleeper",
        theta: Angle = "angle of the spread, from the vertical",
        a: Length = "sleeper spacing",
    | -> Length { smaller(b + h * (2.0 * tan(theta.si())), a) }

    /// Length of the spread area across the track
    spread_across: L = |
        l: Length = "length of the loaded area, across the track",
        h: Length = "thickness of the ballast under the sleeper",
        theta: Angle = "angle of the spread, from the vertical",
    | -> Length { l + h * (2.0 * tan(theta.si())) }

    /// Pressure under the ballast, the areas of the two rails apart
    spread_pressure: p = |
        S_f: Force = "load of the sleeper for the pressure under the ballast",
        B: Length = "width of the spread area",
        L: Length = "length of the spread area",
    | -> Pressure { S_f / (B * L) }

    /// Pressure under the ballast, the areas of the two rails overlapping
    overlapping_pressure: p = |
        S_f: Force = "load of the sleeper for the pressure under the ballast",
        B: Length = "width of the spread area",
        L: Length = "length of the spread area",
        s: Length = "distance between the middles of the two rails",
    | -> Pressure { S_f * 2.0 / (B * (s + L)) }

    /// Pressure of a sleeper on the ballast
    pressure_in_row: q = |
        S_f: Force = "load of the sleeper for the pressure under the ballast",
        b: Length = "width of the loaded area, along the track",
        l: Length = "length of the loaded area, across the track",
    | -> Pressure { S_f / (b * l) }

    /// Distance of a sleeper from the most loaded one
    distance_in_row: y = |
        a: Length = "sleeper spacing",
        j: f64 = "number of the sleeper, counted from the most loaded one",
    | -> Length { a * j }

    /// Share of the pressure that arrives under the corner of a rectangle
    corner_share: K = |
        m: f64 = "width of the rectangle over the depth",
        n: f64 = "length of the rectangle over the depth",
    | -> f64 {
        (m * n / sqrt(1.0 + m * m + n * n) * (1.0 / (1.0 + m * m) + 1.0 / (1.0 + n * n))
            + atan(m * n / sqrt(1.0 + m * m + n * n)))
            / (2.0 * PI)
    }

    /// Share of the pressure of a loaded area that arrives at the point
    area_share: J = |
        y: Length = "distance of the area's middle, along the track",
        z: Length = "distance of the area's middle, across the track",
        b: Length = "width of the loaded area, along the track",
        l: Length = "length of the loaded area, across the track",
        h: Length = "thickness of the ballast under the sleeper",
    | -> f64 {
        corner_share(y / h + b / h / 2.0, z / h + l / h / 2.0)
            - corner_share(y / h - b / h / 2.0, z / h + l / h / 2.0)
            - corner_share(y / h + b / h / 2.0, z / h - l / h / 2.0)
            + corner_share(y / h - b / h / 2.0, z / h - l / h / 2.0)
    }

    /// Part of a loaded area in the pressure under the ballast
    area_in_pressure: p = |
        q: Pressure = "pressure of the sleeper on the ballast",
        J: f64 = "share of it that arrives at the point",
    | -> Pressure { q * J }
}

/// The pressure from all loaded areas.
pub static PRESSURE_OF_AREAS: Sum = Sum {
    result: Symbol {
        name: "p",
        meaning: "vertical pressure under the ballast",
        kind: Kind::Pressure,
    },
    term: &area_in_pressure::FORMULA,
};

/// Spread of the load at a constant angle.
pub const LOAD_SPREAD: MethodInfo = MethodInfo {
    id: "load_spread",
    title: "Spread of the load through the ballast at a constant angle",
    laws: &[
        Law::Formula(&crate::track::load_on_formation::FORMULA),
        Law::Formula(&spread_along::FORMULA),
        Law::Formula(&spread_across::FORMULA),
        Law::Formula(&spread_pressure::FORMULA),
        Law::Formula(&overlapping_pressure::FORMULA),
    ],
    remark: "The last formula holds where L exceeds the distance s of the rails.",
    source: "B. Indraratna, W. Salim and C. Rujikiatkamjorn (2011), Advanced Rail Geotechnology – Ballasted Track, \
             section 2.5.3, for tan θ = 1/2 and one sleeper. Any other angle and the overlap of the areas follow \
             here from equilibrium",
    validity: "Average pressure on the spread area, not its peak. θ from 14° to 45°: sources differ widely, from 14° \
               to 20° by the kind of ballast (J. Holzfeind et al. (eds., 2026), Handbook Railway Infrastructure, section \
               2.4.4) over 26.6° (Indraratna et al.) to 45° (R. Menius and V. Matthews (2017), Bahnbau und \
               Bahninfrastruktur, fig. 10.1, in the ground). Where the areas of neighbouring sleepers would overlap, the \
               neighbours are taken as fully loaded.",
};

/// Boussinesq's half-space under uniformly loaded rectangles.
pub const BOUSSINESQ: MethodInfo = MethodInfo {
    id: "boussinesq",
    title: "Elastic half-space under the loaded areas of all sleepers (Boussinesq, integrated over rectangles)",
    laws: &[
        Law::Formula(&crate::track::place_in_row::FORMULA),
        Law::Formula(&crate::track::load_in_row::FORMULA),
        Law::Formula(&pressure_in_row::FORMULA),
        Law::Formula(&distance_in_row::FORMULA),
        Law::Formula(&corner_share::FORMULA),
        Law::Formula(&area_share::FORMULA),
        Law::Sum(&PRESSURE_OF_AREAS),
    ],
    remark: "The areas under both rails and under the neighbouring sleepers are added: z = 0 for this rail and z = s for \
             the other one.",
    source: "Boussinesq's point load as in D. Li, J. Hyslip, T. Sussmann and S. Chrismer (2016), Railway \
             Geotechnics, eq. (4.14). Its integral over a rectangle is derived here and proven in the tests. The sum \
             over the sleepers as in C. Esveld, Modern Railway Track, digital edition 4.1, section 5.8.3",
    validity: "Ballast and ground as one homogeneous elastic half-space, uniform pressure under the sleeper, \
               pressure at the point below the middle of the most loaded area.",
};

/// Accepted angle of the load spread.
pub const SPREAD_ANGLE: ValidRange = ValidRange {
    unit: "°",
    si_per_unit: PI / 180.0,
    min: 14.0,
    max: 45.0,
    reason: "from the least to the greatest angle in the sources of load_spread",
};
/// Accepted thickness of the ballast under the sleeper.
pub const BALLAST_THICKNESS: ValidRange = ValidRange {
    unit: "m",
    si_per_unit: 1.0,
    min: 0.1,
    max: 1.0,
    reason: OWN_BOUND,
};

/// The method and what only it needs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Method {
    /// See [`LOAD_SPREAD`].
    LoadSpread {
        /// Angle of the spread, measured from the vertical.
        angle: Angle,
    },
    /// See [`BOUSSINESQ`].
    Boussinesq,
}

impl Method {
    /// The description of the method.
    #[must_use]
    pub const fn info(&self) -> &'static MethodInfo {
        match self {
            Self::LoadSpread { .. } => &LOAD_SPREAD,
            Self::Boussinesq => &BOUSSINESQ,
        }
    }
}

/// The areas under the sleepers.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Geometry {
    /// Width of the sleeper's underside, along the track.
    pub contact_width: Traced<Length>,
    /// Length of the loaded area of one rail, across the track.
    pub contact_length: Traced<Length>,
    pub sleeper_spacing: Traced<Length>,
    pub rail_distance: Traced<Length>,
    pub ballast_thickness: Traced<Length>,
}

pub(crate) fn load_spread<R: Recorder>(
    r: &mut R,
    load: Traced<Force>,
    g: &Geometry,
    angle: Angle,
) -> Traced<Pressure> {
    let angle = r.input(
        "theta",
        "angle of the spread, from the vertical",
        "under_ballast.angle",
        angle,
    );
    let along = spread_along::step(r, g.contact_width, g.ballast_thickness, angle, g.sleeper_spacing);
    let across = spread_across::step(r, g.contact_length, g.ballast_thickness, angle);
    if across.value > g.rail_distance.value {
        overlapping_pressure::step(r, load, along, across, g.rail_distance)
    } else {
        spread_pressure::step(r, load, along, across)
    }
}

/// Pressure under the middle of the loaded area of sleeper 0. `load_of(j)` is the load of one rail on sleeper `j`;
/// it is zero where the sleeper would be lifted.
pub(crate) fn boussinesq<R: Recorder>(
    r: &mut R,
    load_of: impl Fn(&mut R, Traced<f64>, Index) -> Traced<Force>,
    g: &Geometry,
) -> Traced<Pressure> {
    /// How far the sum goes, in thicknesses of the ballast. No sleeper carries more than sleeper 0. For an endless row
    /// of such loads the share from beyond the distance R is 3/8·(z/R)⁴ of the whole, here 1.5e-7.
    const REACH: f64 = 40.0;
    let here = r.name(
        "z",
        "distance of the area's middle, across the track",
        Length::new(0.0),
        || Content::Fixed,
    );
    let mut sum = Adding::new(&PRESSURE_OF_AREAS);
    let neighbours = libm::ceil(g.ballast_thickness.value * REACH / g.sleeper_spacing.value).max(1.0);
    let mut j = -neighbours;
    while j <= neighbours {
        // At most 40 · 1.0 m / 0.4 m sleepers, so the number fits.
        #[allow(clippy::cast_possible_truncation)]
        let place = Index::Sleeper(j as i32);
        r.at(place);
        let number = r.name(
            "j",
            "number of the sleeper, counted from the most loaded one",
            j,
            || Content::Fixed,
        );
        let load = load_of(r, number, place);
        let contact = pressure_in_row::step(r, load, g.contact_width, g.contact_length);
        let along = distance_in_row::step(r, g.sleeper_spacing, number);
        for across in [here, g.rail_distance] {
            let share = area_share::step(
                r,
                along,
                across,
                g.contact_width,
                g.contact_length,
                g.ballast_thickness,
            );
            let part = area_in_pressure::step(r, contact, share);
            sum.add(r, part);
        }
        j += 1.0;
    }
    r.at(Index::Whole);
    sum.done(r)
}
