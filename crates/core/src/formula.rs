//! Formulas that are written once. The macro [`formulas!`](crate::formula) makes two things of the same tokens: the
//! function that calculates, and a description with the text of the expression. What the program shows is read from that
//! text, so it cannot say anything else than what is calculated.

use crate::units::Kind;

/// A symbol of a formula.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Symbol {
    /// Its name in the code, for example `E_0` or `Lambda`: a letter or the name of a Greek one, and an index.
    pub name: &'static str,
    /// What it stands for.
    pub meaning: &'static str,
    /// The kind of quantity, which gives its unit.
    pub kind: Kind,
}

/// A formula: the text of the code that calculates it, with its symbols.
#[derive(Debug)]
pub struct Formula {
    /// The name of the function that calculates it.
    pub id: &'static str,
    /// The symbol of the result.
    pub result: Symbol,
    /// The symbols of the expression, in the order of the function's arguments.
    pub parameters: &'static [Symbol],
    /// The expression as the compiler read it.
    pub expression: &'static str,
    /// The compiled function, for arguments and a result in SI units. Whoever reads the text can compare with it.
    pub compiled: fn(&[f64]) -> f64,
}

impl PartialEq for Formula {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Formula {}

/// A sum of terms that one formula gives.
#[derive(Debug, PartialEq, Eq)]
pub struct Sum {
    /// The symbol of the sum.
    pub result: Symbol,
    /// The formula of a term.
    pub term: &'static Formula,
}

/// A value that is found by numbers and not by a formula.
#[derive(Debug, PartialEq, Eq)]
pub struct Numeric {
    /// The symbol of the value.
    pub result: Symbol,
    /// How it is found.
    pub how: &'static str,
}

/// One step of a method.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Law {
    /// A formula.
    Formula(&'static Formula),
    /// A sum.
    Sum(&'static Sum),
    /// A value found by numbers.
    Numeric(&'static Numeric),
}

impl Law {
    /// The symbol of the result.
    #[must_use]
    pub const fn result(&self) -> &'static Symbol {
        match self {
            Self::Formula(formula) => &formula.result,
            Self::Sum(sum) => &sum.result,
            Self::Numeric(numeric) => &numeric.result,
        }
    }
}

/// Defines formulas. Each gives a function `id(arguments)`, and in the module `id` its description `FORMULA` and the
/// function `step`, which calculates the same and records it.
///
/// The expression may use what `docs/adr/0005-formulas.md` lists; a test reads every one of them.
macro_rules! formulas {
    ($(
        #[doc = $meaning:literal]
        $id:ident: $symbol:ident = |$($name:ident: $quantity:ident = $what:literal),+ $(,)?| -> $result:ident
        { $expression:expr }
    )+) => {$(
        #[doc = $meaning]
        #[allow(non_snake_case)]
        #[must_use]
        pub fn $id($($name: $quantity),+) -> $result {
            $expression
        }

        #[doc = concat!("The description of [`", stringify!($id), "`](fn@", stringify!($id), ").")]
        pub mod $id {
            #[allow(unused_imports)]
            use super::*;
            use $crate::formula::{Formula, Symbol};
            use $crate::trace::{Content, Recorder, Traced};
            use $crate::units::Quantity;

            /// The formula as it is shown.
            pub static FORMULA: Formula = Formula {
                id: stringify!($id),
                result: Symbol {
                    name: stringify!($symbol),
                    meaning: $crate::formula::after_space($meaning),
                    kind: <$result>::KIND,
                },
                parameters: &[$(Symbol {
                    name: stringify!($name),
                    meaning: $what,
                    kind: <$quantity>::KIND,
                }),+],
                expression: stringify!($expression),
                compiled,
            };

            #[allow(non_snake_case)]
            fn compiled(arguments: &[f64]) -> f64 {
                let mut arguments = arguments.iter().copied();
                $(let $name = <$quantity>::from_si(arguments.next().unwrap_or(f64::NAN));)+
                super::$id($($name),+).si()
            }

            /// Calculates the formula and records the step.
            #[allow(non_snake_case)]
            // One argument for each symbol of the formula.
            #[allow(clippy::too_many_arguments)]
            pub fn step<R: Recorder>(recorder: &mut R, $($name: Traced<$quantity>),+) -> Traced<$result> {
                let value = super::$id($($name.value),+);
                recorder.record(value, || Content::Formula {
                    formula: &FORMULA,
                    from: ::alloc::vec![$($name.node),+],
                })
            }
        }
    )+};
}
pub(crate) use formulas;

/// A documentation comment without the space after its slashes.
#[must_use]
pub const fn after_space(text: &str) -> &str {
    match text.as_bytes() {
        [b' ', ..] => text.split_at(1).1,
        _ => text,
    }
}

/// The functions that a formula may use beside the four operations.
pub(crate) mod functions {
    pub(crate) use core::f64::consts::{FRAC_2_PI, PI};
    pub(crate) use libm::{atan, cbrt, cos, exp, log as ln, pow, sin, sqrt, tan};

    use crate::units::{Quantity, Speed};

    /// The fourth root.
    pub(crate) fn fourth_root(x: f64) -> f64 {
        sqrt(sqrt(x))
    }

    /// The magnitude.
    pub(crate) fn abs(x: f64) -> f64 {
        x.abs()
    }

    /// The value, or zero where it is negative.
    pub(crate) fn not_negative<Q: Quantity>(quantity: Q) -> Q {
        Q::from_si(quantity.si().max(0.0))
    }

    /// The smaller of two values.
    pub(crate) fn smaller<Q: Quantity + PartialOrd>(a: Q, b: Q) -> Q {
        if a > b {
            b
        } else {
            a
        }
    }

    /// The number of kilometres per hour, for formulas that are made for it.
    pub(crate) fn in_kmh(speed: Speed) -> f64 {
        speed.si() * 3.6
    }
}

/// Every step of every method of this crate, each once.
#[must_use]
pub fn all() -> alloc::vec::Vec<Law> {
    let mut laws: alloc::vec::Vec<Law> = alloc::vec::Vec::new();
    for method in crate::method::all() {
        for law in method.laws {
            if !laws.contains(law) {
                laws.push(*law);
            }
        }
    }
    laws
}
