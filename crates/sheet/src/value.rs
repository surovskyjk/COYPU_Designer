//! Values as an engineer writes them: a fitting unit and a sensible number of digits.

use coypu_designer_core::units::Kind;

use crate::math::{Math, Sign};

/// How many digits a value gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Digits {
    /// A value of the user, with all its digits.
    AsGiven,
    /// A calculated value: four significant digits, or fewer where these are all there are.
    Rounded,
    /// A calculated value beside a known one: six significant digits, or fewer where these are all there are.
    Compared,
}

/// The unit in which a value of a kind is shown, and what one of it is in SI units, as a numerator and a denominator.
fn unit(kind: Kind, si: f64) -> (&'static str, f64, f64) {
    let size = si.abs();
    match kind {
        Kind::Number => ("", 1.0, 1.0),
        Kind::Temperature => ("°C", 1.0, 1.0),
        Kind::TemperatureDifference => ("K", 1.0, 1.0),
        Kind::Length if size < 0.1 && size > 0.0 => ("mm", 1.0, 1e3),
        Kind::Length => ("m", 1.0, 1.0),
        Kind::Area if size < 0.02 => ("cm²", 1.0, 1e4),
        Kind::Area => ("m²", 1.0, 1.0),
        Kind::SectionModulus => ("cm³", 1.0, 1e6),
        Kind::SecondMoment => ("cm⁴", 1.0, 1e8),
        Kind::Force => ("kN", 1e3, 1.0),
        Kind::Moment => ("kN·m", 1e3, 1.0),
        Kind::Pressure if size >= 1e10 => ("GPa", 1e9, 1.0),
        Kind::Pressure if size >= 1e6 => ("MPa", 1e6, 1.0),
        Kind::Pressure => ("kPa", 1e3, 1.0),
        Kind::LineForce => ("kN/m", 1e3, 1.0),
        Kind::Stiffness => ("MN/m", 1e6, 1.0),
        Kind::TrackModulus => ("MN/m²", 1e6, 1.0),
        Kind::BeddingModulus => ("MN/m³", 1e6, 1.0),
        Kind::BendingStiffness => ("kN·m²", 1e3, 1.0),
        Kind::Speed => ("km/h", 1.0, 3.6),
        Kind::ThermalExpansion => ("1/K", 1.0, 1.0),
        Kind::Angle => ("°", core::f64::consts::PI, 180.0),
    }
}

/// Sets a value with its unit.
#[must_use]
pub fn quantity(kind: Kind, si: f64, digits: Digits) -> Math {
    let (unit, numerator, denominator) = unit(kind, si);
    let mut row = parts(si * denominator / numerator, digits);
    if !unit.is_empty() {
        row.push(Math::Unit(unit));
    }
    match row.len() {
        1 => row.remove(0),
        _ => Math::Row(row),
    }
}

/// Sets a number without a unit.
#[must_use]
pub fn number(value: f64, digits: Digits) -> Math {
    quantity(Kind::Number, value, digits)
}

/// The sign, the digits, and a power of ten for very large and very small numbers.
fn parts(value: f64, digits: Digits) -> Vec<Math> {
    if !value.is_finite() {
        return vec![Math::Upright("?".to_owned())];
    }
    // Twelve digits hide the rounding of a conversion such as 300 mm to 0.3 m; nobody enters more.
    let all = trimmed(value.abs(), 12);
    let text = match digits {
        Digits::AsGiven => all,
        Digits::Compared => trimmed(value.abs(), 6),
        Digits::Rounded => {
            let short = trimmed(value.abs(), 4);
            // A value that has only these digits is exact and needs no zeros behind it.
            if short
                .parse::<f64>()
                .is_ok_and(|s| (s - value.abs()).abs() <= 1e-9 * value.abs())
            {
                short
            } else {
                rounded(value.abs(), 4)
            }
        }
    };
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, ""));
    let mut row = Vec::new();
    if value < 0.0 && mantissa != "0" {
        row.push(Math::Sign(Sign::Negative));
    }
    row.push(Math::Number(mantissa.to_owned()));
    if !exponent.is_empty() {
        let ten = Math::Number("10".to_owned());
        let power = match exponent.strip_prefix('-') {
            Some(digits) => Math::Row(vec![Math::Sign(Sign::Negative), Math::Number(digits.to_owned())]),
            None => Math::Number(exponent.to_owned()),
        };
        row.push(Math::Sign(Sign::Dot));
        row.push(Math::Raised(Box::new(ten), Box::new(power)));
    }
    row
}

/// A number with so many significant digits: `22.48`, or `1.150e-5` where it would be very long.
fn rounded(value: f64, significant: i32) -> String {
    if value == 0.0 {
        return "0".to_owned();
    }
    let before = usize::try_from(significant - 1).unwrap_or(0);
    // The standard library rounds and prints this the same way on every system.
    let text = format!("{value:.before$e}");
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let exponent: i32 = exponent.parse().unwrap_or(0);
    if (-3..6).contains(&exponent) {
        let decimals = usize::try_from((significant - 1 - exponent).max(0)).unwrap_or(0);
        format!("{value:.decimals$}")
    } else {
        format!("{mantissa}e{exponent}")
    }
}

/// The same without zeros at the end of the decimals.
fn trimmed(value: f64, significant: i32) -> String {
    let text = rounded(value, significant);
    let (mantissa, exponent) = match text.split_once('e') {
        Some((mantissa, exponent)) => (mantissa, format!("e{exponent}")),
        None => (text.as_str(), String::new()),
    };
    let mantissa = if mantissa.contains('.') {
        mantissa.trim_end_matches('0').trim_end_matches('.')
    } else {
        mantissa
    };
    format!("{mantissa}{exponent}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::write;

    fn shown(kind: Kind, si: f64, digits: Digits) -> String {
        write(&quantity(kind, si, digits))
    }

    #[test]
    fn a_value_of_the_user_keeps_its_digits() {
        for (kind, si, text) in [
            (Kind::Length, 0.3, "0.3 m"),
            (Kind::Length, 0.0, "0 m"),
            (Kind::Length, 65.0 / 1000.0, "65 mm"),
            (Kind::SecondMoment, 3038.3 / 1e8, "3038.3 cm⁴"),
            (Kind::Pressure, 210e9, "210 GPa"),
            (Kind::Pressure, 45.5e6, "45.5 MPa"),
            (Kind::ThermalExpansion, 1.15e-5, "1.15·10^(−5) 1/K"),
            (Kind::Speed, 160.0 / 3.6, "160 km/h"),
            (Kind::Temperature, -30.0, "−30 °C"),
            (Kind::Angle, 40.0 * core::f64::consts::PI / 180.0, "40°"),
            (Kind::Number, 1.0 / 3.0, "0.333333333333"),
        ] {
            assert_eq!(shown(kind, si, Digits::AsGiven), text);
        }
    }

    #[test]
    fn a_calculated_value_has_four_digits_unless_it_is_exact() {
        for (kind, si, text) in [
            (Kind::Length, 0.996_311, "0.9963 m"),
            (Kind::Length, 1.0 + 1e-13, "1 m"),
            (Kind::Length, 0.002_5, "2.5 mm"),
            (Kind::Moment, 24_999.999_999_99, "25 kN·m"),
            (Kind::Moment, 25_000.4, "25.00 kN·m"),
            (Kind::Force, 0.0, "0 kN"),
            (Kind::Force, -1_234_560.0, "−1235 kN"),
            (Kind::Number, 0.000_012_345, "1.234·10^(−5)"),
            (Kind::Number, 9.999_96, "10.00"),
        ] {
            assert_eq!(shown(kind, si, Digits::Rounded), text);
        }
    }
}
