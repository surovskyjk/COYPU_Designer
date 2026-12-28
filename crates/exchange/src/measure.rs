//! Values with units, as the exchange format writes them: `{"value": 60, "unit": "MPa"}`.

use coypu_designer_core::units::{
    Angle, Area, BeddingModulus, Force, Length, LineForce, Moment, Pressure, Quantity, SecondMoment,
    SectionModulus, Speed, Stiffness, Temperature, ThermalExpansion, TrackModulus,
};
use serde::de::{Deserialize, Deserializer, Error};

/// A unit's name and what one of it is in SI units, as a numerator and a denominator. Two whole numbers keep the
/// conversion exact where one factor such as 0.001 would round twice.
pub(crate) type Unit = (&'static str, f64, f64);

/// The dimension of a value and its accepted units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Dimension {
    pub name: &'static str,
    pub units: &'static [Unit],
}

impl Dimension {
    fn unit(&self, name: &str) -> Result<&'static Unit, String> {
        self.units.iter().find(|unit| unit.0 == name).ok_or_else(|| {
            let accepted: Vec<&str> = self.units.iter().map(|unit| unit.0).collect();
            format!(
                "\"{name}\" is not a unit of {}; use {}",
                self.name,
                accepted.join(", ")
            )
        })
    }

    pub fn to_si(self, value: f64, unit: &str) -> Result<f64, String> {
        self.unit(unit)
            .map(|&(_, numerator, denominator)| value * numerator / denominator)
    }

    pub fn express(self, si: f64, unit: &str) -> Result<f64, String> {
        self.unit(unit)
            .map(|&(_, numerator, denominator)| si * denominator / numerator)
    }
}

/// A quantity that the exchange format knows.
pub(crate) trait Measurable: Quantity {
    const DIMENSION: Dimension;
}

macro_rules! measurable {
    ($($quantity:ident, $name:literal, [$(($unit:literal, $numerator:expr, $denominator:expr)),+];)*) => {
        /// Every dimension of the format.
        const DIMENSIONS: &[Dimension] = &[PURE_NUMBER, $($quantity::DIMENSION),*];
    $(
        impl Measurable for $quantity {
            const DIMENSION: Dimension =
                Dimension { name: $name, units: &[$(($unit, $numerator, $denominator)),+] };
        }
    )*};
}

measurable! {
    Length, "length", [("m", 1.0, 1.0), ("cm", 1.0, 1e2), ("mm", 1.0, 1e3)];
    Area, "area", [("m2", 1.0, 1.0), ("cm2", 1.0, 1e4), ("mm2", 1.0, 1e6)];
    SectionModulus, "section modulus", [("m3", 1.0, 1.0), ("cm3", 1.0, 1e6), ("mm3", 1.0, 1e9)];
    SecondMoment, "second moment of area", [("m4", 1.0, 1.0), ("cm4", 1.0, 1e8), ("mm4", 1.0, 1e12)];
    Force, "force", [("N", 1.0, 1.0), ("kN", 1e3, 1.0), ("MN", 1e6, 1.0)];
    Moment, "bending moment", [("N.m", 1.0, 1.0), ("kN.m", 1e3, 1.0)];
    Pressure, "pressure, stress or modulus",
        [("Pa", 1.0, 1.0), ("kPa", 1e3, 1.0), ("MPa", 1e6, 1.0), ("GPa", 1e9, 1.0), ("N/mm2", 1e6, 1.0)];
    LineForce, "force per length", [("N/m", 1.0, 1.0), ("kN/m", 1e3, 1.0), ("N/mm", 1e3, 1.0)];
    Stiffness, "stiffness of a support", [("N/m", 1.0, 1.0), ("kN/mm", 1e6, 1.0), ("MN/m", 1e6, 1.0)];
    TrackModulus, "track modulus", [("N/m2", 1.0, 1.0), ("MN/m2", 1e6, 1.0), ("N/mm2", 1e6, 1.0)];
    BeddingModulus, "bedding modulus", [("N/m3", 1.0, 1.0), ("MN/m3", 1e6, 1.0), ("N/mm3", 1e9, 1.0)];
    Speed, "speed", [("m/s", 1.0, 1.0), ("km/h", 1.0, 3.6)];
    Temperature, "temperature", [("degC", 1.0, 1.0)];
    ThermalExpansion, "thermal expansion", [("1/K", 1.0, 1.0)];
    Angle, "angle", [("rad", 1.0, 1.0), ("deg", core::f64::consts::PI, 180.0)];
}

/// A number without a unit, such as a dynamic factor.
pub(crate) const PURE_NUMBER: Dimension = Dimension {
    name: "pure number",
    units: &[("1", 1.0, 1.0)],
};

/// A quantity that is read from a value and its unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measure<Q>(pub(crate) Q);

/// A value with its unit, before the dimension is known.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawMeasure {
    pub(crate) value: f64,
    pub(crate) unit: String,
}

impl RawMeasure {
    /// The same value in another unit of the same dimension.
    pub(crate) fn express(&self, unit: &str) -> Option<f64> {
        let has = |dimension: &&Dimension| dimension.unit(&self.unit).is_ok() && dimension.unit(unit).is_ok();
        // Units of the same name in two dimensions, such as N/m2, have the same size in both.
        let dimension = DIMENSIONS.iter().find(has)?;
        dimension
            .express(dimension.to_si(self.value, &self.unit).ok()?, unit)
            .ok()
    }
}

impl<'de, Q: Measurable> Deserialize<'de> for Measure<Q> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = RawMeasure::deserialize(deserializer)?;
        Q::DIMENSION
            .to_si(raw.value, &raw.unit)
            .map(|si| Self(Q::from_si(si)))
            .map_err(D::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn length(value: f64, unit: &str) -> f64 {
        Length::DIMENSION.to_si(value, unit).unwrap()
    }

    #[test]
    fn units_convert_without_an_extra_rounding() {
        assert_eq!(length(300.0, "mm").to_bits(), 0.3_f64.to_bits());
        assert_eq!(length(30.0, "cm").to_bits(), 0.3_f64.to_bits());
        assert_eq!(
            Speed::DIMENSION.to_si(180.0, "km/h").unwrap().to_bits(),
            50.0_f64.to_bits()
        );
        assert_eq!(
            Pressure::DIMENSION.express(45e6, "N/mm2").unwrap().to_bits(),
            45.0_f64.to_bits()
        );
        assert_eq!(BeddingModulus::DIMENSION.to_si(0.1, "N/mm3"), Ok(1e8));
        assert_eq!(Angle::DIMENSION.to_si(180.0, "deg"), Ok(core::f64::consts::PI));
    }

    #[test]
    fn a_wrong_unit_names_the_right_ones() {
        assert_eq!(
            Length::DIMENSION.to_si(1.0, "kN").unwrap_err(),
            "\"kN\" is not a unit of length; use m, cm, mm"
        );
    }
}
