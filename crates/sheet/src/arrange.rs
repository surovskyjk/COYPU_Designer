//! Brings a formula into the form in which people write it: one fraction instead of several divisions, numbers first,
//! and equal factors as a power. A test compares its value with the one of the code.

use coypu_designer_core::formula::Formula;

use crate::read::{Expression, Function, Operator};

/// A formula as it is shown.
#[derive(Clone, Debug, PartialEq)]
pub enum Shown {
    /// A number, by its digits.
    Number(String),
    /// π.
    Pi,
    /// A symbol, by its place among the parameters.
    Symbol(usize),
    /// A speed, of which the formula takes the number of kilometres per hour.
    InKmh(Box<Shown>),
    /// The negative of a value.
    Negative(Box<Shown>),
    /// A sum. `true` stands for a term that is subtracted.
    Sum(Vec<(bool, Shown)>),
    /// A product.
    Product(Vec<Shown>),
    /// A fraction.
    Fraction(Box<Shown>, Box<Shown>),
    /// A power.
    Power(Box<Shown>, Box<Shown>),
    /// A root of the given degree.
    Root(u8, Box<Shown>),
    /// A power of e.
    Exponential(Box<Shown>),
    /// A function with the name it has in print.
    Function(&'static str, Box<Shown>),
    /// The magnitude.
    Magnitude(Box<Shown>),
    /// The greatest (`max`) or the smallest (`min`) of several values.
    Extreme(&'static str, Vec<Shown>),
    /// Another formula.
    Law(&'static Formula, Vec<Shown>),
}

/// The factors of a product with its divisors.
#[derive(Default)]
struct Factors {
    negative: bool,
    above: Side,
    below: Side,
}

#[derive(Default)]
struct Side {
    numbers: Vec<String>,
    others: Vec<Shown>,
}

/// Brings an expression into the form that is shown.
#[must_use]
pub fn arrange(expression: &Expression) -> Shown {
    match expression {
        Expression::Number(_, digits) => Shown::Number(plain(digits)),
        Expression::Pi => Shown::Pi,
        Expression::Symbol(place) => Shown::Symbol(*place),
        Expression::Operation(Operator::Add | Operator::Subtract, ..) => {
            let mut terms = Vec::new();
            sum(expression, &mut terms);
            Shown::Sum(terms)
        }
        Expression::TwoOverPi
        | Expression::Negative(_)
        | Expression::Operation(Operator::Multiply | Operator::Divide, ..) => {
            let mut factors = Factors::default();
            factors.take(expression, false);
            factors.build()
        }
        Expression::Call(function, arguments) => call(*function, arguments.iter().map(arrange).collect()),
        Expression::Law(formula, arguments) => Shown::Law(formula, arguments.iter().map(arrange).collect()),
    }
}

/// The terms in their order. Only the left side is opened: what stands in brackets on the right stays there.
fn sum(expression: &Expression, terms: &mut Vec<(bool, Shown)>) {
    let (subtracted, term) = match expression {
        Expression::Operation(operator @ (Operator::Add | Operator::Subtract), left, right) => {
            sum(left, terms);
            (*operator == Operator::Subtract, right.as_ref())
        }
        other => (false, other),
    };
    terms.push(match arrange(term) {
        Shown::Negative(term) => (!subtracted, *term),
        term => (subtracted, term),
    });
}

fn call(function: Function, mut arguments: Vec<Shown>) -> Shown {
    let second = if arguments.len() > 1 {
        arguments.pop()
    } else {
        None
    };
    let Some(first) = arguments.pop().map(Box::new) else {
        return Shown::Product(Vec::new());
    };
    match (function, second) {
        (Function::Power, Some(exponent)) => Shown::Power(first, Box::new(exponent)),
        (Function::Smaller, Some(second)) => Shown::Extreme("min", vec![*first, second]),
        (Function::NotNegative, _) => Shown::Extreme("max", vec![*first, Shown::Number("0".to_owned())]),
        (Function::FourthRoot, _) => Shown::Root(4, first),
        (Function::CubeRoot, _) => Shown::Root(3, first),
        (Function::SquareRoot, _) => Shown::Root(2, first),
        (Function::Exponential, _) => Shown::Exponential(first),
        (Function::Magnitude, _) => Shown::Magnitude(first),
        (Function::InKmh, _) => Shown::InKmh(first),
        (Function::Logarithm, _) => Shown::Function("ln", first),
        (Function::Sine, _) => Shown::Function("sin", first),
        (Function::Cosine, _) => Shown::Function("cos", first),
        (Function::Tangent, _) => Shown::Function("tan", first),
        (Function::Arctangent, _) => Shown::Function("arctan", first),
        // The reader gives these two their second argument.
        (Function::Power | Function::Smaller, None) => *first,
    }
}

impl Factors {
    fn side(&mut self, below: bool) -> &mut Side {
        if below {
            &mut self.below
        } else {
            &mut self.above
        }
    }

    fn take(&mut self, expression: &Expression, below: bool) {
        match expression {
            Expression::Operation(Operator::Multiply, a, b) => {
                self.take(a, below);
                self.take(b, below);
            }
            Expression::Operation(Operator::Divide, a, b) => {
                self.take(a, below);
                self.take(b, !below);
            }
            Expression::Negative(of) => {
                self.negative = !self.negative;
                self.take(of, below);
            }
            Expression::Number(_, digits) => self.side(below).numbers.push(plain(digits)),
            Expression::TwoOverPi => {
                self.side(below).numbers.push("2".to_owned());
                self.side(!below).others.push(Shown::Pi);
            }
            other => {
                let factor = arrange(other);
                self.side(below).others.push(factor);
            }
        }
    }

    fn build(self) -> Shown {
        let (mut above, below) = (self.above.factors(), self.below.factors());
        let shown = if below.is_empty() {
            one(above)
        } else {
            // A bracket that is itself as high as a fraction reads better behind the fraction than on top of it.
            let mut behind = Vec::new();
            if above.len() > 1 {
                let is_high =
                    |factor: &Shown| matches!(factor, Shown::Sum(terms) if terms.iter().any(|t| high(&t.1)));
                (behind, above) = above.into_iter().partition(is_high);
            }
            let fraction = Shown::Fraction(Box::new(one(above)), Box::new(one(below)));
            if behind.is_empty() {
                fraction
            } else {
                behind.insert(0, fraction);
                Shown::Product(behind)
            }
        };
        if self.negative {
            Shown::Negative(Box::new(shown))
        } else {
            shown
        }
    }
}

fn high(shown: &Shown) -> bool {
    match shown {
        Shown::Fraction(..) => true,
        Shown::Product(factors) => factors.iter().any(high),
        _ => false,
    }
}

/// A product, or its only factor, or 1.
fn one(mut factors: Vec<Shown>) -> Shown {
    match factors.len() {
        0 => Shown::Number("1".to_owned()),
        1 => factors.remove(0),
        _ => Shown::Product(factors),
    }
}

impl Side {
    /// Numbers first, then the others in their order, equal ones as a power.
    fn factors(self) -> Vec<Shown> {
        let mut factors: Vec<Shown> = self
            .numbers
            .into_iter()
            .filter(|digits| digits != "1")
            .map(Shown::Number)
            .collect();
        let mut counted: Vec<(Shown, usize)> = Vec::new();
        for factor in self.others {
            match counted.iter_mut().find(|(known, _)| *known == factor) {
                Some((_, count)) => *count += 1,
                None => counted.push((factor, 1)),
            }
        }
        factors.extend(counted.into_iter().map(|(factor, count)| match count {
            1 => factor,
            _ => Shown::Power(Box::new(factor), Box::new(Shown::Number(count.to_string()))),
        }));
        factors
    }
}

/// `2.0` in the code is 2 in print.
fn plain(digits: &str) -> String {
    match digits.split_once('.') {
        Some((whole, part)) if part.bytes().all(|b| b == b'0') => whole.to_owned(),
        _ => digits.to_owned(),
    }
}

#[cfg(test)]
impl Shown {
    /// The value of the form that is shown.
    pub(crate) fn value(&self, arguments: &[f64]) -> f64 {
        let list = |of: &[Shown]| -> Vec<f64> { of.iter().map(|x| x.value(arguments)).collect() };
        match self {
            Self::Number(digits) => digits.parse().unwrap(),
            Self::Pi => core::f64::consts::PI,
            Self::Symbol(place) => arguments[*place],
            Self::InKmh(of) => of.value(arguments) * 3.6,
            Self::Negative(of) => -of.value(arguments),
            Self::Sum(terms) => terms.iter().fold(0.0, |sum, (subtracted, term)| {
                let term = term.value(arguments);
                sum + if *subtracted { -term } else { term }
            }),
            Self::Product(of) => list(of).iter().product(),
            Self::Fraction(above, below) => above.value(arguments) / below.value(arguments),
            Self::Power(of, exponent) => libm::pow(of.value(arguments), exponent.value(arguments)),
            Self::Root(degree, of) => libm::pow(of.value(arguments), 1.0 / f64::from(*degree)),
            Self::Exponential(of) => libm::exp(of.value(arguments)),
            Self::Function(name, of) => {
                let x = of.value(arguments);
                match *name {
                    "ln" => libm::log(x),
                    "sin" => libm::sin(x),
                    "cos" => libm::cos(x),
                    "tan" => libm::tan(x),
                    "arctan" => libm::atan(x),
                    other => panic!("{other}"),
                }
            }
            Self::Magnitude(of) => of.value(arguments).abs(),
            Self::Extreme(name, of) => {
                let choose = if *name == "max" { f64::max } else { f64::min };
                list(of).into_iter().reduce(choose).unwrap()
            }
            Self::Law(formula, of) => arrange(crate::read::expression(formula).unwrap()).value(&list(of)),
        }
    }
}
