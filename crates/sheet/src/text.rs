//! Formulas on one line of plain text, for the report and the exchange format.

use crate::math::{Math, Sign};

/// Writes a formula as text.
#[must_use]
pub fn write(math: &Math) -> String {
    let mut out = String::new();
    put(math, &mut out);
    out
}

fn put(math: &Math, out: &mut String) {
    match math {
        Math::Row(row) => {
            for (i, piece) in row.iter().enumerate() {
                // sin ξ, but arctan(…).
                let space =
                    *piece == Math::Sign(Sign::Of) && !matches!(row.get(i + 1), Some(Math::Brackets(_)));
                put(piece, out);
                if space {
                    out.push(' ');
                }
            }
        }
        Math::Letter(text) | Math::Upright(text) | Math::Number(text) => out.push_str(text),
        Math::Unit(unit) => {
            if *unit != "°" {
                out.push(' ');
            }
            out.push_str(unit);
        }
        Math::Sign(sign) => out.push_str(match sign {
            Sign::Plus => " + ",
            Sign::Minus => " − ",
            Sign::Negative => "−",
            Sign::Times | Sign::Dot => "·",
            Sign::Of => "",
            Sign::Slash => "/",
            Sign::Equals => " = ",
            Sign::Comma => ", ",
            Sign::Semicolon => "; ",
        }),
        Math::Fraction(above, below) => {
            grouped(above, is_sum(above), out);
            out.push('/');
            grouped(
                below,
                matches!(below.as_ref(), Math::Row(_) | Math::Fraction(..)),
                out,
            );
        }
        Math::Root(degree, of) => {
            out.push_str(match degree {
                3 => "³√(",
                4 => "⁴√(",
                _ => "√(",
            });
            put(of, out);
            out.push(')');
        }
        Math::Raised(base, exponent) => {
            put(base, out);
            match exponent.as_ref() {
                Math::Number(digits) if digits == "2" => out.push('²'),
                Math::Number(digits) if digits == "3" => out.push('³'),
                Math::Number(digits) if digits == "4" => out.push('⁴'),
                other => {
                    out.push('^');
                    grouped(other, matches!(other, Math::Row(_)), out);
                }
            }
        }
        Math::Lowered(base, index) => {
            put(base, out);
            out.push('_');
            let mut inside = String::new();
            put(index, &mut inside);
            out.push_str(&inside.replace(", ", ","));
        }
        Math::Brackets(inside) => grouped(inside, true, out),
        Math::Bars(inside) => {
            out.push('|');
            put(inside, out);
            out.push('|');
        }
        Math::Total(index) => {
            out.push_str("Σ_");
            out.push_str(index);
            out.push(' ');
        }
    }
}

fn grouped(math: &Math, brackets: bool, out: &mut String) {
    if brackets {
        out.push('(');
    }
    put(math, out);
    if brackets {
        out.push(')');
    }
}

fn is_sum(math: &Math) -> bool {
    matches!(math, Math::Row(row)
        if row.iter().any(|piece| matches!(piece, Math::Sign(Sign::Plus | Sign::Minus))))
}
