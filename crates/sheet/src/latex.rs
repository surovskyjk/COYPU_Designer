//! LaTeX. The text needs `amsmath` and nothing else.

use crate::math::{Math, Sign};

/// Writes a formula for math mode.
#[must_use]
pub fn write(math: &Math) -> String {
    let mut out = String::new();
    put(math, &mut out);
    out
}

fn put(math: &Math, out: &mut String) {
    let group = |of: &Math, out: &mut String| {
        out.push('{');
        put(of, out);
        out.push('}');
    };
    match math {
        Math::Row(row) => row.iter().for_each(|piece| put(piece, out)),
        Math::Letter(text) => letter(text, out),
        Math::Upright(text) => match text.as_str() {
            "ln" | "sin" | "cos" | "tan" | "arctan" | "max" | "min" => {
                out.push('\\');
                out.push_str(text);
                out.push(' ');
            }
            _ => {
                out.push_str("\\mathrm{");
                escape(text, out);
                out.push('}');
            }
        },
        Math::Number(digits) => out.push_str(&digits.replace(',', "{,}")),
        Math::Unit(unit) => self::unit(unit, out),
        Math::Sign(sign) => out.push_str(match sign {
            Sign::Plus => " + ",
            Sign::Minus => " - ",
            Sign::Negative => "-",
            Sign::Times => "\\,",
            Sign::Dot => " \\cdot ",
            Sign::Of => "",
            Sign::Slash => "/",
            Sign::Equals => " = ",
            Sign::Comma => ", ",
            Sign::Semicolon => ";\\, ",
        }),
        Math::Fraction(above, below) => {
            out.push_str("\\frac");
            group(above, out);
            group(below, out);
        }
        Math::Root(degree, of) => {
            out.push_str("\\sqrt");
            if *degree != 2 {
                out.push_str(&format!("[{degree}]"));
            }
            group(of, out);
        }
        Math::Raised(base, exponent) => {
            group(base, out);
            out.push('^');
            group(exponent, out);
        }
        Math::Lowered(base, index) => {
            put(base, out);
            out.push('_');
            group(index, out);
        }
        Math::Brackets(inside) => {
            out.push_str("\\left(");
            put(inside, out);
            out.push_str("\\right)");
        }
        Math::Bars(inside) => {
            out.push_str("\\left|");
            put(inside, out);
            out.push_str("\\right|");
        }
        Math::Total(index) => {
            out.push_str("\\sum_{");
            out.push_str(index);
            out.push_str("} ");
        }
    }
}

fn letter(text: &str, out: &mut String) {
    let mut letters = text.chars();
    match (letters.next().and_then(greek), letters.next()) {
        (Some(command), None) => out.push_str(command),
        _ => escape(text, out),
    }
}

fn greek(letter: char) -> Option<&'static str> {
    Some(match letter {
        'Δ' => "\\Delta ",
        'Λ' => "\\Lambda ",
        'Σ' => "\\Sigma ",
        'α' => "\\alpha ",
        'β' => "\\beta ",
        'ε' => "\\varepsilon ",
        'η' => "\\eta ",
        'θ' => "\\vartheta ",
        'λ' => "\\lambda ",
        'μ' => "\\mu ",
        'ν' => "\\nu ",
        'ξ' => "\\xi ",
        'π' => "\\pi ",
        'σ' => "\\sigma ",
        'φ' => "\\varphi ",
        _ => return None,
    })
}

fn unit(unit: &str, out: &mut String) {
    if unit != "°" {
        out.push_str("\\,");
    }
    out.push_str("\\mathrm{");
    for c in unit.chars() {
        match c {
            '²' => out.push_str("^{2}"),
            '³' => out.push_str("^{3}"),
            '⁴' => out.push_str("^{4}"),
            '·' => out.push_str("\\cdot "),
            '°' => out.push_str("{}^{\\circ}"),
            c => out.push(c),
        }
    }
    out.push('}');
}

/// Text in LaTeX, with nothing left that LaTeX would take for a command.
#[must_use]
pub fn text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    escape(text, &mut out);
    out
}

fn escape(text: &str, out: &mut String) {
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\textbackslash{}"),
            '{' | '}' | '$' | '&' | '#' | '%' | '_' => {
                out.push('\\');
                out.push(c);
            }
            '~' => out.push_str("\\textasciitilde{}"),
            '^' => out.push_str("\\textasciicircum{}"),
            // The fonts of LaTeX have these in math only.
            '<' | '>' | '|' => out.push_str(&format!("${c}$")),
            '≤' => out.push_str("$\\leq$"),
            '≥' => out.push_str("$\\geq$"),
            '−' => out.push_str("$-$"),
            '·' => out.push_str("$\\cdot$"),
            '±' => out.push_str("$\\pm$"),
            '°' => out.push_str("${}^{\\circ}$"),
            '²' => out.push_str("${}^{2}$"),
            '³' => out.push_str("${}^{3}$"),
            '⁴' => out.push_str("${}^{4}$"),
            '–' => out.push_str("--"),
            c if greek(c).is_some() => out.push_str(&format!("${}$", greek(c).unwrap_or_default().trim())),
            '\u{2009}' | '\u{202f}' => out.push_str("\\,"),
            c if c.is_control() => out.push(' '),
            c if is_in_the_fonts(c) => out.push(c),
            // An unknown character would stop pdflatex. Its number says what is missing.
            c => out.push_str(&format!("[U+{:04X}]", u32::from(c))),
        }
    }
}

/// Whether pdflatex sets a character with Latin Modern: tried for each of them.
const fn is_in_the_fonts(c: char) -> bool {
    match c {
        'Ħ' | 'ħ' | 'ĸ' | 'Ŀ' | 'ŀ' | 'ŉ' | 'Ŧ' | 'ŧ' | 'ſ' => false,
        ' '..='~' | '\u{a0}'..='\u{17f}' | 'Ș'..='ț' => true,
        '\u{2010}'..='\u{2012}' | '—' | '―' | '‘' | '’' | '‚' | '“' | '”' | '„' => true,
        '†' | '‡' | '•' | '…' | '‰' | '‹' | '›' | '€' | '№' | '™' | '→' => true,
        _ => false,
    }
}

/// The widest right side that stands on one line of a page, in widths of the letter m.
const WIDEST: f64 = 36.0;

/// The parts of an equation below each other, for `align*` or `aligned`. A sum that is too long gets more lines.
#[must_use]
pub fn aligned(parts: &[Math]) -> String {
    let mut parts = parts.iter();
    let mut out = parts.next().map(write).unwrap_or_default();
    for (i, part) in parts.enumerate() {
        if i > 0 {
            out.push_str(" \\\\\n");
        }
        out.push_str(" &= ");
        let mut width = 0.0;
        let long = self::width(part) > WIDEST;
        let pieces = match part {
            Math::Row(row) if long => row.as_slice(),
            part => core::slice::from_ref(part),
        };
        for (at, piece) in pieces.iter().enumerate() {
            let to_next_sign: f64 = pieces
                .iter()
                .skip(at + 1)
                .take_while(|piece| !is_sign(piece))
                .map(self::width)
                .sum();
            if is_sign(piece) && width + to_next_sign > WIDEST {
                out.push_str(" \\\\\n &\\quad");
                width = 0.0;
            }
            put(piece, &mut out);
            width += self::width(piece);
        }
    }
    out
}

fn is_sign(piece: &Math) -> bool {
    matches!(piece, Math::Sign(Sign::Plus | Sign::Minus))
}

/// About how wide a piece is set, in widths of the letter m.
fn width(math: &Math) -> f64 {
    let letters = |text: &str| text.chars().fold(0.0, |sum, _| sum + 0.55);
    match math {
        Math::Row(row) => row.iter().map(width).sum(),
        Math::Letter(text) | Math::Upright(text) | Math::Number(text) => letters(text),
        Math::Unit(unit) => 0.2 + letters(unit),
        Math::Sign(Sign::Plus | Sign::Minus | Sign::Equals) => 1.4,
        Math::Sign(Sign::Dot | Sign::Negative) => 0.8,
        Math::Sign(_) => 0.3,
        Math::Fraction(above, below) => 0.3 + width(above).max(width(below)),
        Math::Root(_, of) => 1.0 + width(of),
        Math::Raised(base, small) | Math::Lowered(base, small) => width(base) + 0.7 * width(small),
        Math::Brackets(of) | Math::Bars(of) => 0.9 + width(of),
        Math::Total(_) => 1.6,
    }
}
