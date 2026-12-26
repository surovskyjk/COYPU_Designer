//! Vertical pressure on the formation, under the ballast.

use core::f64::consts::PI;

use crate::error::ValidRange;
use crate::method::Method as MethodInfo;
use crate::units::{Angle, Force, Length, Pressure, Quantity};

/// Spread of the load at a constant angle.
pub const LOAD_SPREAD: MethodInfo = MethodInfo {
    id: "load_spread",
    title: "Spread of the load through the ballast at a constant angle",
    formula: "p = S / (B·L) with B = min(b + 2h·tan θ, a) and L = l + 2h·tan θ; where L exceeds the distance s of \
              the rails, the two areas overlap and p = 2S / (B·(s + L)). Units: S in N; b, l, h, a, s in m; θ \
              measured from the vertical; p in Pa.",
    source: "N. F. Doyle (1980), Railway track design: a review of current practice, Bureau of Transport \
             Economics, Occasional Paper 35, chapter 5 (load spread 1:1 and 2:1)",
    validity: "Average pressure on the spread area, not its peak. θ from 20° to 45°, ballast from 0.1 m to 1 m. \
               Where the areas of neighbouring sleepers would overlap, the neighbours are taken as fully loaded.",
};

/// Boussinesq's half-space under uniformly loaded rectangles.
pub const BOUSSINESQ: MethodInfo = MethodInfo {
    id: "boussinesq",
    title: "Elastic half-space under the loaded areas of all sleepers (Boussinesq, integrated by Newmark)",
    formula: "Under the corner of a rectangle B × L with uniform pressure p, at the depth z, with m = B/z and \
              n = L/z: σ = p/(2π)·[ m·n/√(1+m²+n²)·(1/(1+m²) + 1/(1+n²)) + arctan(m·n/√(1+m²+n²)) ]. The \
              rectangles of both rails and of the neighbouring sleepers are added. Units: p, σ in Pa; B, L, z in m.",
    source: "J. Boussinesq (1885), Application des potentiels à l'étude de l'équilibre et du mouvement des solides \
             élastiques; N. M. Newmark (1935), Simplified computation of vertical pressures in elastic \
             foundations, University of Illinois, Engineering Experiment Station, Circular 24",
    validity: "Ballast and ground as one homogeneous elastic half-space, uniform pressure under the sleeper, \
               pressure at the point below the middle of the most loaded area. Ballast from 0.1 m to 1 m.",
};

/// Accepted angle of the load spread.
pub const SPREAD_ANGLE: ValidRange = ValidRange {
    unit: "°",
    si_per_unit: PI / 180.0,
    min: 20.0,
    max: 45.0,
    reason: "angles in use for ballast",
};
/// Accepted thickness of the ballast under the sleeper.
pub const BALLAST_THICKNESS: ValidRange = ValidRange {
    unit: "m",
    si_per_unit: 1.0,
    min: 0.1,
    max: 1.0,
    reason: "ballast beds in use",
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
    pub contact_width: Length,
    /// Length of the loaded area of one rail, across the track.
    pub contact_length: Length,
    pub sleeper_spacing: Length,
    pub rail_distance: Length,
    pub ballast_thickness: Length,
}

pub(crate) fn load_spread(load: Force, g: &Geometry, angle: Angle) -> Pressure {
    let widening = g.ballast_thickness * (2.0 * libm::tan(angle.si()));
    let along = g.contact_width + widening;
    let along = if along > g.sleeper_spacing {
        g.sleeper_spacing
    } else {
        along
    };
    let across = g.contact_length + widening;
    if across > g.rail_distance {
        load * 2.0 / (along * (g.rail_distance + across))
    } else {
        load / (along * across)
    }
}

/// Pressure under the middle of the loaded area of sleeper 0. `load_of(j)` is the load of one rail on sleeper `j`;
/// it is zero where the sleeper would be lifted.
pub(crate) fn boussinesq(load_of: impl Fn(i32) -> Force, g: &Geometry) -> Pressure {
    /// Sleepers on each side. At 10 sleepers, some 6 m away, a load adds less than 1e-5 of its contact pressure.
    const NEIGHBOURS: i32 = 10;
    let mut sum = Pressure::new(0.0);
    for j in -NEIGHBOURS..=NEIGHBOURS {
        let contact = load_of(j) / (g.contact_width * g.contact_length);
        let along = g.sleeper_spacing * f64::from(j);
        for across in [Length::new(0.0), g.rail_distance] {
            sum = sum + contact * rectangle(along, across, g);
        }
    }
    sum
}

/// Share of the contact pressure that arrives below a point which lies `along` and `across` from the middle of the
/// rectangle.
fn rectangle(along: Length, across: Length, g: &Geometry) -> f64 {
    let z = g.ballast_thickness;
    let (x, y) = (along / z, across / z);
    let (b, l) = (g.contact_width / z / 2.0, g.contact_length / z / 2.0);
    corner(x + b, y + l) - corner(x - b, y + l) - corner(x + b, y - l) + corner(x - b, y - l)
}

/// Newmark's integral for the corner of a rectangle; odd in both sides, so that corners add up with their signs.
fn corner(m: f64, n: f64) -> f64 {
    let root = libm::sqrt(1.0 + m * m + n * n);
    let q = m * n / root;
    (q * (1.0 / (1.0 + m * m) + 1.0 / (1.0 + n * n)) + libm::atan(q)) / (2.0 * PI)
}
