//! What a method states about itself, with its formulas as they are calculated.

use coypu_designer_core::formula::{Formula, Law, Symbol};
use coypu_designer_core::method::Method;
use coypu_designer_core::units::Kind;
use serde::Serialize;

use crate::language::Language;
use crate::math::{general, symbol, Math};
use crate::steps::capitalised;
use crate::text::write;

/// A method for the reader.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Described {
    /// Its identifier in the exchange format.
    pub id: &'static str,
    /// Its name.
    pub title: String,
    /// Its formulas, in the order of the calculation.
    pub laws: Vec<DescribedLaw>,
    /// What the formulas alone do not say.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub remark: String,
    /// The public source, in its own language.
    pub source: &'static str,
    /// The validity range.
    pub validity: String,
}

/// A formula of a method.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DescribedLaw {
    /// The symbol of the result.
    pub symbol: Math,
    /// What it stands for.
    pub meaning: String,
    /// The right side; none for a value that is found by numbers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub formula: Option<Math>,
    /// How a value is found that has no formula.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub how: Option<String>,
    /// The symbols of the right side.
    pub symbols: Vec<DescribedSymbol>,
}

/// A symbol of a formula.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DescribedSymbol {
    /// The symbol.
    pub symbol: Math,
    /// What it stands for.
    pub meaning: String,
    /// The unit that the formula takes; empty for a number.
    pub unit: &'static str,
}

/// The sum of a formula over all wheels or sleepers, on the right side of the equation.
fn summed(term: &Formula) -> Math {
    let over = if term.parameters.iter().any(|symbol| symbol.name == "J") {
        "j"
    } else {
        "i"
    };
    Math::Row(vec![Math::Total(over), general(term)])
}

/// Describes a method in a language.
#[must_use]
pub fn describe(method: &Method, language: Language) -> Described {
    let meaning = |symbol: &Symbol| capitalised(language.text(symbol.meaning));
    let symbols = |formula: &Formula| {
        let describe = |of: &Symbol| DescribedSymbol {
            symbol: symbol(of.name, None),
            meaning: meaning(of),
            unit: shown_unit(of.kind),
        };
        formula.parameters.iter().map(describe).collect()
    };
    let law = |law: &Law| match law {
        Law::Formula(formula) => DescribedLaw {
            symbol: symbol(formula.result.name, None),
            meaning: meaning(&formula.result),
            formula: Some(general(formula).in_language(language)),
            how: None,
            symbols: symbols(formula),
        },
        Law::Sum(sum) => DescribedLaw {
            symbol: symbol(sum.result.name, None),
            meaning: meaning(&sum.result),
            formula: Some(summed(sum.term).in_language(language)),
            how: None,
            symbols: symbols(sum.term),
        },
        Law::Numeric(numeric) => DescribedLaw {
            symbol: symbol(numeric.result.name, None),
            meaning: meaning(&numeric.result),
            formula: None,
            how: Some(language.text(numeric.how).to_owned()),
            symbols: Vec::new(),
        },
    };
    Described {
        id: method.id,
        title: language.text(method.title).to_owned(),
        laws: method.laws.iter().map(law).collect(),
        remark: language.text(method.remark).to_owned(),
        source: method.source,
        validity: language.text(method.validity).to_owned(),
    }
}

/// The formulas of a method as plain English text, with every symbol, its unit and its meaning.
#[must_use]
pub fn on_one_line(method: &Method) -> String {
    let mut formulas: Vec<String> = Vec::new();
    let mut symbols: Vec<(&Symbol, String)> = Vec::new();
    let mut found_by_numbers: Vec<&'static str> = Vec::new();
    for law in method.laws {
        let (result, term) = match law {
            Law::Formula(formula) => (formula.result, Some((general(formula), formula.parameters))),
            Law::Sum(sum) => (sum.result, Some((summed(sum.term), sum.term.parameters))),
            Law::Numeric(numeric) => {
                found_by_numbers.push(numeric.how);
                (numeric.result, None)
            }
        };
        if let Some((right, parameters)) = term {
            formulas.push(write(&Math::equal(symbol(result.name, None), right)));
            symbols.extend(parameters.iter().map(|of| (of, of.meaning.to_owned())));
        }
        symbols.push((law.result(), in_a_sentence(result.meaning)));
    }
    let mut sentences = vec![formulas.join("; ")];
    sentences.extend(found_by_numbers.into_iter().map(str::to_owned));
    sentences.push(method.remark.to_owned());
    let mut known: Vec<&str> = Vec::new();
    let mut list: Vec<String> = Vec::new();
    for (of, meaning) in symbols {
        // A symbol keeps its first meaning here; the steps of a calculation say more.
        if !known.contains(&of.name) {
            known.push(of.name);
            let unit = shown_unit(of.kind);
            let space = if unit.is_empty() { "" } else { " in " };
            list.push(format!(
                "{}{space}{unit}: {meaning}",
                write(&symbol(of.name, None))
            ));
        }
    }
    if !list.is_empty() {
        sentences.push(format!("Symbols: {}", list.join("; ")));
    }
    sentences
        .into_iter()
        .filter(|sentence| !sentence.is_empty())
        .map(|sentence| {
            if sentence.ends_with('.') {
                sentence
            } else {
                sentence + "."
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The unit that a formula takes: the SI unit, but km/h for a speed, because the only formula with a speed is made for it.
const fn shown_unit(kind: Kind) -> &'static str {
    match kind {
        Kind::Speed => "km/h",
        kind => kind.si_unit(),
    }
}

/// The meaning of a result is the heading of its formula and begins with a capital letter.
fn in_a_sentence(heading: &str) -> String {
    let mut letters = heading.chars();
    letters
        .next()
        .map_or_else(String::new, |first| first.to_lowercase().chain(letters).collect())
}
