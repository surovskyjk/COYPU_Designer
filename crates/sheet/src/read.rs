//! Reads the text of a formula into a tree and works it out again.
//!
//! The text is the code that the compiler read. A small part of the language is enough: the four operations, the
//! functions of the core and calls of other formulas. A test reads every formula and compares its value with the one of
//! the compiled function, bit by bit.

use std::collections::HashMap;
use std::sync::LazyLock;

use coypu_designer_core::formula::{all, Formula, Law};

/// A formula as a tree.
#[derive(Clone, Debug, PartialEq)]
pub enum Expression {
    /// A number and its digits in the code.
    Number(f64, String),
    /// π.
    Pi,
    /// 2/π.
    TwoOverPi,
    /// A symbol, by its place among the parameters.
    Symbol(usize),
    /// The negative of an expression.
    Negative(Box<Expression>),
    /// One of the four operations.
    Operation(Operator, Box<Expression>, Box<Expression>),
    /// A function of the core.
    Call(Function, Vec<Expression>),
    /// Another formula.
    Law(&'static Formula, Vec<Expression>),
}

/// The four operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operator {
    /// Sum.
    Add,
    /// Difference.
    Subtract,
    /// Product.
    Multiply,
    /// Quotient.
    Divide,
}

/// The functions that a formula may use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Function {
    /// Fourth root.
    FourthRoot,
    /// Square root.
    SquareRoot,
    /// Cube root.
    CubeRoot,
    /// The power of e.
    Exponential,
    /// The natural logarithm.
    Logarithm,
    /// A power.
    Power,
    /// Sine.
    Sine,
    /// Cosine.
    Cosine,
    /// Tangent.
    Tangent,
    /// Arctangent.
    Arctangent,
    /// The magnitude.
    Magnitude,
    /// The value, or zero where it is negative.
    NotNegative,
    /// The smaller of two values.
    Smaller,
    /// The number of kilometres per hour.
    InKmh,
}

impl Function {
    /// The function of a name in the code, with the number of its arguments.
    fn named(name: &str) -> Option<(Self, usize)> {
        Some(match name {
            "fourth_root" => (Self::FourthRoot, 1),
            "sqrt" => (Self::SquareRoot, 1),
            "cbrt" => (Self::CubeRoot, 1),
            "exp" => (Self::Exponential, 1),
            "ln" => (Self::Logarithm, 1),
            "pow" => (Self::Power, 2),
            "sin" => (Self::Sine, 1),
            "cos" => (Self::Cosine, 1),
            "tan" => (Self::Tangent, 1),
            "atan" => (Self::Arctangent, 1),
            "abs" => (Self::Magnitude, 1),
            "not_negative" => (Self::NotNegative, 1),
            "smaller" => (Self::Smaller, 2),
            "in_kmh" => (Self::InKmh, 1),
            _ => return None,
        })
    }

    /// The value. The core uses the same functions of `libm`, so the bits are the same.
    fn value(self, x: f64, y: f64) -> f64 {
        match self {
            Self::FourthRoot => libm::sqrt(libm::sqrt(x)),
            Self::SquareRoot => libm::sqrt(x),
            Self::CubeRoot => libm::cbrt(x),
            Self::Exponential => libm::exp(x),
            Self::Logarithm => libm::log(x),
            Self::Power => libm::pow(x, y),
            Self::Sine => libm::sin(x),
            Self::Cosine => libm::cos(x),
            Self::Tangent => libm::tan(x),
            Self::Arctangent => libm::atan(x),
            Self::Magnitude => x.abs(),
            Self::NotNegative => x.max(0.0),
            Self::Smaller => {
                if x > y {
                    y
                } else {
                    x
                }
            }
            Self::InKmh => x * 3.6,
        }
    }
}

/// Every formula of the core, by the name of its function.
static FORMULAS: LazyLock<HashMap<&'static str, &'static Formula>> = LazyLock::new(|| {
    let formula = |law: Law| match law {
        Law::Formula(formula) => Some(formula),
        Law::Sum(sum) => Some(sum.term),
        Law::Numeric(_) => None,
    };
    all()
        .into_iter()
        .filter_map(formula)
        .map(|formula| (formula.id, formula))
        .collect()
});

/// Every formula of the core, read once.
static EXPRESSIONS: LazyLock<HashMap<&'static str, Expression>> = LazyLock::new(|| {
    FORMULAS
        .values()
        .filter_map(|formula| parse(formula).ok().map(|expression| (formula.id, expression)))
        .collect()
});

/// Every formula of the core, those of the sums included, in the order of their names.
#[must_use]
pub fn formulas() -> Vec<&'static Formula> {
    let mut formulas: Vec<_> = FORMULAS.values().copied().collect();
    formulas.sort_by_key(|formula| formula.id);
    formulas
}

/// The tree of a formula of the core. A test makes sure that every one can be read.
#[must_use]
pub fn expression(formula: &Formula) -> Option<&'static Expression> {
    EXPRESSIONS.get(formula.id)
}

/// Works a formula out from the text that is shown, for arguments in SI units.
#[must_use]
pub fn work_out(formula: &Formula, arguments: &[f64]) -> Option<f64> {
    expression(formula)?.value(arguments)
}

impl Expression {
    fn value(&self, arguments: &[f64]) -> Option<f64> {
        Some(match self {
            Self::Number(value, _) => *value,
            Self::Pi => core::f64::consts::PI,
            Self::TwoOverPi => core::f64::consts::FRAC_2_PI,
            Self::Symbol(place) => *arguments.get(*place)?,
            Self::Negative(of) => -of.value(arguments)?,
            Self::Operation(operator, a, b) => {
                let (a, b) = (a.value(arguments)?, b.value(arguments)?);
                match operator {
                    Operator::Add => a + b,
                    Operator::Subtract => a - b,
                    Operator::Multiply => a * b,
                    Operator::Divide => a / b,
                }
            }
            Self::Call(function, of) => {
                let x = of.first()?.value(arguments)?;
                // Functions of one argument do not look at the second.
                let y = of.get(1).map_or(Some(0.0), |y| y.value(arguments))?;
                function.value(x, y)
            }
            Self::Law(formula, of) => {
                let of: Option<Vec<f64>> = of.iter().map(|x| x.value(arguments)).collect();
                work_out(formula, &of?)?
            }
        })
    }
}

/// Reads the text of a formula.
///
/// # Errors
///
/// What the text holds that this program does not know.
pub fn parse(formula: &Formula) -> Result<Expression, String> {
    let mut reader = Reader {
        text: formula.expression,
        formula,
    };
    let expression = reader.sum()?;
    match reader.peek() {
        None => Ok(expression),
        Some(rest) => Err(format!("\"{rest}\" is not expected in {}", formula.expression)),
    }
}

struct Reader<'a> {
    /// What is still to be read.
    text: &'a str,
    formula: &'a Formula,
}

impl<'a> Reader<'a> {
    fn peek(&mut self) -> Option<char> {
        self.text = self.text.trim_start();
        self.text.chars().next()
    }

    fn take(&mut self, c: char) -> bool {
        let found = self.peek() == Some(c);
        if found {
            self.text = self.text.get(c.len_utf8()..).unwrap_or("");
        }
        found
    }

    fn expect(&mut self, c: char) -> Result<(), String> {
        if self.take(c) {
            Ok(())
        } else {
            Err(format!("\"{c}\" is expected before \"{}\"", self.text))
        }
    }

    fn word(&mut self, belongs: impl Fn(char) -> bool) -> &'a str {
        self.text = self.text.trim_start();
        let end = self.text.find(|c| !belongs(c)).unwrap_or(self.text.len());
        let (word, rest) = self.text.split_at(end);
        self.text = rest;
        word
    }

    fn name(&mut self) -> &'a str {
        self.word(|c| c.is_ascii_alphanumeric() || c == '_')
    }

    fn sum(&mut self) -> Result<Expression, String> {
        let mut left = self.product()?;
        loop {
            let operator = if self.take('+') {
                Operator::Add
            } else if self.take('-') {
                Operator::Subtract
            } else {
                return Ok(left);
            };
            left = Expression::Operation(operator, Box::new(left), Box::new(self.product()?));
        }
    }

    fn product(&mut self) -> Result<Expression, String> {
        let mut left = self.signed()?;
        loop {
            let operator = if self.take('*') {
                Operator::Multiply
            } else if self.take('/') {
                Operator::Divide
            } else {
                return Ok(left);
            };
            left = Expression::Operation(operator, Box::new(left), Box::new(self.signed()?));
        }
    }

    fn signed(&mut self) -> Result<Expression, String> {
        if self.take('-') {
            return Ok(Expression::Negative(Box::new(self.signed()?)));
        }
        let value = self.value()?;
        // `.si()` takes the number out of a quantity; every quantity is stored in its SI unit, so nothing changes.
        while self.take('.') {
            let method = self.name();
            if method != "si" {
                return Err(format!("the method \"{method}\" is not known"));
            }
            self.expect('(')?;
            self.expect(')')?;
        }
        Ok(value)
    }

    fn value(&mut self) -> Result<Expression, String> {
        if self.take('(') {
            let inside = self.sum()?;
            self.expect(')')?;
            return Ok(inside);
        }
        if self.peek().is_some_and(|c| c.is_ascii_digit()) {
            let digits = self.word(|c| c.is_ascii_digit() || c == '.' || c == '_');
            let digits = digits.replace('_', "");
            let value = digits
                .parse()
                .map_err(|_| format!("\"{digits}\" is not a number"))?;
            return Ok(Expression::Number(value, digits));
        }
        let name = self.name();
        if self.text.starts_with("::") {
            // `Length::new(x)` gives a number its quantity, in SI units.
            self.text = self.text.get(2..).unwrap_or("");
            let function = self.name();
            let mut arguments = self.arguments()?;
            return match (function, arguments.pop(), arguments.is_empty()) {
                ("new", Some(argument), true) => Ok(argument),
                _ => Err(format!("\"{name}::{function}\" is not known")),
            };
        }
        if self.peek() == Some('(') {
            let arguments = self.arguments()?;
            if let Some((function, count)) = Function::named(name) {
                if arguments.len() == count {
                    return Ok(Expression::Call(function, arguments));
                }
            }
            return match FORMULAS.get(name) {
                Some(formula) if formula.parameters.len() == arguments.len() => {
                    Ok(Expression::Law(formula, arguments))
                }
                _ => Err(format!(
                    "\"{name}\" with {} arguments is not known",
                    arguments.len()
                )),
            };
        }
        match name {
            "PI" => return Ok(Expression::Pi),
            "FRAC_2_PI" => return Ok(Expression::TwoOverPi),
            _ => {}
        }
        let place = self
            .formula
            .parameters
            .iter()
            .position(|symbol| symbol.name == name);
        place
            .map(Expression::Symbol)
            .ok_or_else(|| format!("\"{name}\" is no symbol of {}", self.formula.id))
    }

    fn arguments(&mut self) -> Result<Vec<Expression>, String> {
        self.expect('(')?;
        let mut arguments = Vec::new();
        while !self.take(')') {
            arguments.push(self.sum()?);
            if !self.take(',') {
                self.expect(')')?;
                break;
            }
        }
        Ok(arguments)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Numbers that look like chance and are the same on every system.
    fn arguments(seed: &mut u64, count: usize) -> Vec<f64> {
        let mut next = || {
            *seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            0.3 + 2.4 * ((*seed >> 33) as f64 / f64::from(1_u32 << 31))
        };
        (0..count).map(|_| next()).collect()
    }

    /// What is shown is what is calculated: every formula is read, and its tree gives the bits of the compiled function.
    #[test]
    fn every_formula_reads_as_it_is_calculated() {
        let mut seed = 1;
        assert!(formulas().len() > 40);
        for formula in formulas() {
            let expression = parse(formula).unwrap_or_else(|why| panic!("{}: {why}", formula.id));
            let shown = crate::arrange::arrange(&expression);
            for _ in 0..500 {
                let arguments = arguments(&mut seed, formula.parameters.len());
                let compiled = (formula.compiled)(&arguments);
                let read = expression.value(&arguments).unwrap();
                assert_eq!(
                    read.to_bits(),
                    compiled.to_bits(),
                    "{} of {arguments:?}",
                    formula.id
                );
                // The form of print has another order of the operations, so its last digits differ.
                let print = shown.value(&arguments);
                assert!(
                    (print - compiled).abs() <= 1e-12 * compiled.abs().max(1.0)
                        || (print.is_nan() && compiled.is_nan()),
                    "{} of {arguments:?}: {print} and {compiled}",
                    formula.id
                );
            }
        }
    }

    #[test]
    fn what_is_not_known_is_refused() {
        // Its symbols are c and a.
        let formula = *FORMULAS.get("modulus_from_stiffness").unwrap();
        for (expression, why) in [
            ("a + ", "\"\" is no symbol"),
            ("(a", "\")\" is expected"),
            ("a c", "\"c\" is not expected"),
            ("a * x", "\"x\" is no symbol"),
            ("exp(a, a)", "with 2 arguments is not known"),
            ("a.powi()", "the method \"powi\""),
            ("Length::zero(a)", "\"Length::zero\" is not known"),
            ("1.2.3", "is not a number"),
        ] {
            let text = parse(&Formula {
                expression,
                ..*formula
            })
            .expect_err(expression);
            assert!(text.contains(why), "{expression}: {text}");
        }
    }
}
