//! A formula as it is set: letters, fractions, roots and brackets. The writers for MathML, LaTeX and text start here.

use coypu_designer_core::formula::{Formula, Symbol};
use coypu_designer_core::trace::Index;

use serde::ser::{Serialize, SerializeStruct, Serializer};

use crate::arrange::Shown;
use crate::language::Language;

/// A piece of set mathematics.
#[derive(Clone, Debug, PartialEq)]
pub enum Math {
    /// Pieces beside each other.
    Row(Vec<Math>),
    /// A letter that stands for a quantity.
    Letter(String),
    /// Upright text: a word in an index, or the name of a function.
    Upright(String),
    /// Digits with their decimal mark.
    Number(String),
    /// The unit behind a number, with a space before it.
    Unit(&'static str),
    /// A sign between two pieces.
    Sign(Sign),
    /// A fraction.
    Fraction(Box<Math>, Box<Math>),
    /// A root of the given degree.
    Root(u8, Box<Math>),
    /// A power.
    Raised(Box<Math>, Box<Math>),
    /// An index.
    Lowered(Box<Math>, Box<Math>),
    /// Round brackets.
    Brackets(Box<Math>),
    /// The bars of a magnitude.
    Bars(Box<Math>),
    /// The sign of a sum over an index.
    Total(&'static str),
}

/// The signs between pieces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    /// `+`
    Plus,
    /// `−`
    Minus,
    /// The minus of a negative value, close to what follows.
    Negative,
    /// A product that is not written.
    Times,
    /// A product with a dot.
    Dot,
    /// Between a function and its argument.
    Of,
    /// A division on one line.
    Slash,
    /// `=`
    Equals,
    /// Between the values of a list.
    Comma,
    /// Between the values of a list whose numbers have a decimal comma.
    Semicolon,
}

impl Math {
    /// Two pieces that are equal.
    #[must_use]
    pub fn equal(left: Self, right: Self) -> Self {
        Self::Row(vec![left, Self::Sign(Sign::Equals), right])
    }

    /// The same with the decimal mark of a language. Everything is made with a point.
    #[must_use]
    pub fn in_language(self, language: Language) -> Self {
        if language.decimal_mark() == '.' {
            return self;
        }
        let inner = |of: Box<Self>| Box::new(of.in_language(language));
        match self {
            Self::Row(row) => Self::Row(row.into_iter().map(|piece| piece.in_language(language)).collect()),
            Self::Number(digits) => Self::Number(digits.replace('.', &language.decimal_mark().to_string())),
            Self::Sign(Sign::Comma) => Self::Sign(Sign::Semicolon),
            Self::Fraction(above, below) => Self::Fraction(inner(above), inner(below)),
            Self::Root(degree, of) => Self::Root(degree, inner(of)),
            Self::Raised(base, exponent) => Self::Raised(inner(base), inner(exponent)),
            // The comma of an index is no decimal mark, and an index holds no broken numbers.
            Self::Lowered(base, index) => Self::Lowered(inner(base), index),
            Self::Brackets(of) => Self::Brackets(inner(of)),
            Self::Bars(of) => Self::Bars(inner(of)),
            other => other,
        }
    }

    pub(crate) fn list(of: Vec<Self>) -> Self {
        let mut row = Vec::with_capacity(of.len() * 2);
        for piece in of {
            if !row.is_empty() {
                row.push(Self::Sign(Sign::Comma));
            }
            row.push(piece);
        }
        Self::Row(row)
    }

    /// Whether the piece begins with digits.
    fn begins_with_digits(&self) -> bool {
        match self {
            Self::Number(_) => true,
            Self::Row(row) => row.first().is_some_and(Self::begins_with_digits),
            Self::Raised(base, _) => base.begins_with_digits(),
            _ => false,
        }
    }
}

const GREEK: [(&str, &str); 14] = [
    ("Delta", "Δ"),
    ("Lambda", "Λ"),
    ("alpha", "α"),
    ("eta", "η"),
    ("lambda", "λ"),
    ("mu", "μ"),
    ("nu", "ν"),
    ("phi", "φ"),
    ("sigma", "σ"),
    ("theta", "θ"),
    ("xi", "ξ"),
    ("beta", "β"),
    ("epsilon", "ε"),
    ("pi", "π"),
];

fn letter(name: &str) -> Option<&'static str> {
    GREEK
        .iter()
        .find(|(word, _)| *word == name)
        .map(|(_, letter)| *letter)
}

/// Sets a symbol: `Lambda` is Λ, `E_0` has an index, and `Delta_L` is ΔL. `index` is added to an index that is there.
#[must_use]
pub fn symbol(name: &str, index: Option<Math>) -> Math {
    let mut parts = name.split('_');
    let base = parts.next().unwrap_or(name);
    let mut parts: Vec<&str> = parts.collect();
    let mut set = Math::Letter(letter(base).unwrap_or(base).to_owned());
    if base == "Delta" && !parts.is_empty() {
        set = Math::Row(vec![set, Math::Letter(parts.remove(0).to_owned())]);
    }
    let mut below: Vec<Math> = parts
        .into_iter()
        .map(|part| match letter(part) {
            Some(greek) => Math::Letter(greek.to_owned()),
            None if part.bytes().all(|b| b.is_ascii_digit()) => Math::Number(part.to_owned()),
            None => Math::Upright(part.to_owned()),
        })
        .collect();
    below.extend(index);
    match below.len() {
        0 => set,
        1 => Math::Lowered(Box::new(set), Box::new(below.remove(0))),
        _ => Math::Lowered(Box::new(set), Box::new(Math::list(below))),
    }
}

/// The index that a place gives to a symbol. Wheels, layers and sleepers are counted from 1 for the reader, the sleepers
/// from the most loaded one, which is 0.
#[must_use]
pub fn index(place: Index) -> Option<Math> {
    let number = |n: String| Math::Number(n);
    match place {
        Index::Whole => None,
        Index::Layer(i) | Index::Wheel(i) => Some(number((i + 1).to_string())),
        Index::Sleeper(j) => Some(number(j.to_string())),
        Index::SleeperWheel(j, i) => Some(Math::list(vec![
            number(j.to_string()),
            number((i + 1).to_string()),
        ])),
        Index::Cold => Some(Math::Upright("c".to_owned())),
        Index::Hot => Some(Math::Upright("h".to_owned())),
    }
}

/// The index of a whole row of equal steps: i for a wheel, j for a sleeper.
#[must_use]
pub fn running_index(place: Index) -> Option<Math> {
    let letter = |letter: &str| Math::Letter(letter.to_owned());
    match place {
        Index::Wheel(_) => Some(letter("i")),
        Index::Sleeper(_) => Some(letter("j")),
        Index::SleeperWheel(..) => Some(Math::list(vec![letter("j"), letter("i")])),
        _ => index(place),
    }
}

/// What stands in the place of a symbol.
pub trait Leaves {
    /// The symbol itself, or its value.
    fn symbol(&self, place: usize) -> Math;
    /// A speed as the number of kilometres per hour.
    fn in_kmh(&self, place: usize) -> Math;
}

/// The symbols of a formula as it is written down in general.
pub struct Symbols<'a>(pub &'a [Symbol]);

impl Leaves for Symbols<'_> {
    fn symbol(&self, place: usize) -> Math {
        symbol(self.0.get(place).map_or("?", |symbol| symbol.name), None)
    }
    fn in_kmh(&self, place: usize) -> Math {
        self.symbol(place)
    }
}

/// Sets a formula in general, without its left side.
#[must_use]
pub fn general(formula: &Formula) -> Math {
    set_formula(formula, &Symbols(formula.parameters))
}

/// Sets the expression of a formula with the given leaves.
#[must_use]
pub fn set_formula(formula: &Formula, leaves: &dyn Leaves) -> Math {
    crate::read::expression(formula).map_or_else(
        // Not reached while the test that reads every formula passes. The code itself says the same.
        || Math::Upright(formula.expression.to_owned()),
        |expression| set(&crate::arrange::arrange(expression), leaves),
    )
}

/// Sets an arranged expression.
#[must_use]
pub fn set(shown: &Shown, leaves: &dyn Leaves) -> Math {
    let inside = |of: &Shown| Box::new(set(of, leaves));
    match shown {
        Shown::Number(digits) => Math::Number(digits.clone()),
        Shown::Pi => Math::Letter("π".to_owned()),
        Shown::Symbol(place) => leaves.symbol(*place),
        Shown::InKmh(of) => match of.as_ref() {
            Shown::Symbol(place) => leaves.in_kmh(*place),
            other => set(other, leaves),
        },
        Shown::Negative(of) => Math::Row(vec![Math::Sign(Sign::Negative), factor(of, leaves, true)]),
        Shown::Sum(terms) => {
            let mut row = Vec::with_capacity(terms.len() * 2);
            for (i, (subtracted, term)) in terms.iter().enumerate() {
                match (i, subtracted) {
                    (0, false) => {}
                    (0, true) => row.push(Math::Sign(Sign::Negative)),
                    (_, false) => row.push(Math::Sign(Sign::Plus)),
                    (_, true) => row.push(Math::Sign(Sign::Minus)),
                }
                let piece = set(term, leaves);
                let nested = matches!(term, Shown::Sum(_)) || (!row.is_empty() && is_negative(&piece));
                row.push(if nested {
                    Math::Brackets(Box::new(piece))
                } else {
                    piece
                });
            }
            Math::Row(row)
        }
        Shown::Product(factors) => {
            let mut row: Vec<Math> = Vec::with_capacity(factors.len() * 2);
            for of in factors {
                let piece = factor(of, leaves, !row.is_empty());
                if let Some(before) = row.last() {
                    let digits = piece.begins_with_digits() || is_value(before) || is_value(&piece);
                    row.push(Math::Sign(if digits { Sign::Dot } else { Sign::Times }));
                }
                row.push(piece);
            }
            Math::Row(row)
        }
        Shown::Fraction(above, below) => Math::Fraction(inside(above), inside(below)),
        Shown::Power(of, exponent) => {
            let base = set(of, leaves);
            let simple = matches!(base, Math::Letter(_) | Math::Number(_) | Math::Lowered(..));
            let base = if simple {
                base
            } else {
                Math::Brackets(Box::new(base))
            };
            let exponent = match set(exponent, leaves) {
                Math::Fraction(above, below) => Math::Row(vec![*above, Math::Sign(Sign::Slash), *below]),
                exponent => exponent,
            };
            Math::Raised(Box::new(base), Box::new(exponent))
        }
        Shown::Root(degree, of) => Math::Root(*degree, inside(of)),
        Shown::Exponential(of) => Math::Raised(Box::new(Math::Upright("e".to_owned())), inside(of)),
        Shown::Function(name, of) => {
            let argument = set(of, leaves);
            let argument = if matches!(argument, Math::Letter(_) | Math::Lowered(..)) {
                argument
            } else {
                Math::Brackets(Box::new(argument))
            };
            Math::Row(vec![
                Math::Upright((*name).to_owned()),
                Math::Sign(Sign::Of),
                argument,
            ])
        }
        Shown::Magnitude(of) => Math::Bars(inside(of)),
        Shown::Extreme(name, of) => call(Math::Upright((*name).to_owned()), of, leaves),
        Shown::Law(formula, of) => call(symbol(formula.result.name, None), of, leaves),
    }
}

fn call(name: Math, of: &[Shown], leaves: &dyn Leaves) -> Math {
    let arguments = Math::list(of.iter().map(|x| set(x, leaves)).collect());
    Math::Row(vec![name, Math::Brackets(Box::new(arguments))])
}

/// A factor of a product, in brackets where they are needed.
fn factor(of: &Shown, leaves: &dyn Leaves, follows: bool) -> Math {
    let piece = set(of, leaves);
    if matches!(of, Shown::Sum(_)) || (follows && is_negative(&piece)) {
        Math::Brackets(Box::new(piece))
    } else {
        piece
    }
}

fn is_negative(piece: &Math) -> bool {
    match piece {
        Math::Sign(Sign::Negative) => true,
        Math::Row(row) => row.first().is_some_and(is_negative),
        _ => false,
    }
}

/// The three forms of a formula, for a program that shows it.
impl Serialize for Math {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut forms = serializer.serialize_struct("Math", 3)?;
        forms.serialize_field("mathml", &crate::mathml::formula(self, false))?;
        forms.serialize_field("latex", &crate::latex::write(self))?;
        forms.serialize_field("text", &crate::text::write(self))?;
        forms.end()
    }
}

/// Whether a piece is a value rather than a symbol. Values are joined by dots.
fn is_value(piece: &Math) -> bool {
    match piece {
        Math::Unit(_) => true,
        Math::Row(row) => row.iter().any(|piece| matches!(piece, Math::Unit(_))) || value_only(row),
        Math::Raised(base, _) => is_value(base),
        Math::Brackets(inside) => is_value(inside),
        _ => false,
    }
}

/// A number with a sign or a power of ten.
fn value_only(row: &[Math]) -> bool {
    row.iter().all(|piece| match piece {
        Math::Number(_) | Math::Sign(Sign::Negative | Sign::Dot) => true,
        Math::Raised(base, _) => matches!(base.as_ref(), Math::Number(_)),
        _ => false,
    })
}
