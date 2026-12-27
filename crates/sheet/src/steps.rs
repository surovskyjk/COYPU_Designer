//! The record of a calculation as steps that a reader can follow and check.
//!
//! Every step has its formula with the symbols, the formula with the values, and the result. Steps that are the same for
//! every wheel or sleeper stand in a table below their sum. The formula of each step is worked out once more from the
//! text that is shown, and the step says whether the same number came out.

use std::collections::{BTreeSet, HashSet};

use coypu_designer_core::formula::{Formula, Symbol};
use coypu_designer_core::trace::{Content, Index, Node, Trace};
use serde::Serialize;

use crate::language::Language;
use crate::math::{index, running_index, set_formula, symbol, Leaves, Math, Sign};
use crate::read::{self, Expression};
use crate::value::{number, quantity, Digits};

/// Longer tables show their greatest terms only.
const MOST_ROWS: usize = 12;

/// The steps of one calculation.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Sheet {
    /// The steps. Each one depends on earlier ones only.
    pub steps: Vec<Step>,
    /// Which step gives which result.
    pub results: Vec<Found>,
}

/// The step that gives a result.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Found {
    /// The last part of the result's key in the exchange format.
    pub key: &'static str,
    /// The layer, counted from 0 at the bottom, where every layer has this result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layer: Option<usize>,
    /// The number of the step.
    pub step: usize,
}

/// One step.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Step {
    /// The symbol.
    pub symbol: Math,
    /// What it stands for.
    pub meaning: String,
    /// The layer or the temperature that the step belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// The value with its unit.
    pub value: Math,
    /// The value in SI units, with all its digits.
    #[serde(skip)]
    pub si: f64,
    /// Where the value comes from.
    pub origin: Origin,
    /// The steps that it depends on.
    pub from: Vec<usize>,
}

/// Where a value comes from.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Origin {
    /// From the user.
    Input {
        /// The field in the exchange format.
        field: String,
    },
    /// Fixed by the program.
    Fixed,
    /// From a formula.
    Formula {
        /// The right side with symbols.
        shown: Math,
        /// The right side with values.
        inserted: Math,
        /// Formulas that this one uses.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        helpers: Vec<Definition>,
        /// Whether the shown formula gives the same number, to the last bit.
        same: bool,
    },
    /// A sum over the wheels or the sleepers.
    Sum {
        /// The sum with symbols.
        shown: Math,
        /// What every term is made of.
        terms: Vec<Definition>,
        /// Formulas that these use.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        helpers: Vec<Definition>,
        /// The terms.
        table: Table,
        /// Whether the shown formulas give the same number, to the last bit.
        same: bool,
    },
    /// The greatest of several values.
    Greatest {
        /// The values with symbols.
        shown: Math,
        /// The values.
        inserted: Math,
        /// Whether it is their greatest.
        same: bool,
    },
    /// Found by numbers, not by a formula.
    Numeric {
        /// How it is found.
        how: String,
    },
}

/// A symbol with its meaning and, where it has one, its formula.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Definition {
    /// The symbol.
    pub symbol: Math,
    /// What it stands for.
    pub meaning: String,
    /// The right side of its formula.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub formula: Option<Math>,
}

/// The terms of a sum.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Table {
    /// The symbols above the columns.
    pub columns: Vec<Math>,
    /// The rows, in the order in which they are added.
    pub rows: Vec<Vec<Math>>,
    /// What is left out of the rows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rest: Option<Rest>,
}

/// The terms that a table does not show.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Rest {
    /// How many.
    pub count: usize,
    /// Their sum.
    pub sum: Math,
}

impl Sheet {
    /// The steps that lead to a step, and itself, in the order of the calculation.
    #[must_use]
    pub fn leading_to(&self, step: usize) -> Vec<usize> {
        let mut found = BTreeSet::new();
        let mut open = vec![step];
        while let Some(next) = open.pop() {
            if found.insert(next) {
                open.extend(self.steps.get(next).into_iter().flat_map(|step| &step.from));
            }
        }
        found.into_iter().collect()
    }

    /// Whether every shown formula gives the calculated number.
    #[must_use]
    pub fn is_same(&self) -> bool {
        self.steps.iter().all(|step| step.origin.is_same() != Some(false))
    }
}

impl Origin {
    /// Whether the shown formula gives the calculated number, where there is a formula.
    #[must_use]
    pub const fn is_same(&self) -> Option<bool> {
        match self {
            Self::Formula { same, .. } | Self::Sum { same, .. } | Self::Greatest { same, .. } => Some(*same),
            Self::Input { .. } | Self::Fixed | Self::Numeric { .. } => None,
        }
    }
}

/// Makes the sheet of a recorded calculation. `name` gives the name of a layer, where the user gave one.
#[must_use]
pub fn sheet(trace: &Trace, language: Language, name: &dyn Fn(usize) -> Option<String>) -> Sheet {
    let writer = Writer {
        trace,
        language,
        name,
    };
    let mut numbers = vec![usize::MAX; trace.nodes.len()];
    let mut steps = Vec::new();
    for (i, (node, number)) in trace.nodes.iter().zip(&mut numbers).enumerate() {
        if !is_folded(node.index) {
            *number = steps.len();
            steps.push(writer.step(i, node));
        }
    }
    for step in &mut steps {
        step.from = step
            .from
            .iter()
            .filter_map(|&node| numbers.get(node).copied())
            .collect();
    }
    let results = trace
        .results
        .iter()
        .filter_map(|&(key, place, node)| {
            Some(Found {
                key,
                layer: match place {
                    Index::Layer(i) => Some(i),
                    _ => None,
                },
                step: *numbers.get(node)?,
            })
        })
        .collect();
    Sheet { steps, results }
}

/// Whether the steps of a place stand in the table of a sum.
const fn is_folded(place: Index) -> bool {
    matches!(
        place,
        Index::Wheel(_) | Index::Sleeper(_) | Index::SleeperWheel(..)
    )
}

struct Writer<'a> {
    trace: &'a Trace,
    language: Language,
    name: &'a dyn Fn(usize) -> Option<String>,
}

/// One value in the chain of formulas that makes a term.
struct Link<'a> {
    id: usize,
    node: &'a Node,
    /// The parameter for which the value stands, where it comes from outside the term.
    outside: Option<&'a Symbol>,
}

impl<'a> Writer<'a> {
    fn node(&self, id: usize) -> Option<&'a Node> {
        self.trace.nodes.get(id)
    }

    fn text(&self, english: &'static str) -> String {
        self.language.text(english).to_owned()
    }

    /// The meaning of a symbol. It stands alone, so it begins with a capital letter.
    fn meaning(&self, english: &'static str) -> String {
        capitalised(self.language.text(english))
    }

    fn set(&self, math: Math) -> Math {
        math.in_language(self.language)
    }

    fn step(&self, id: usize, node: &'a Node) -> Step {
        let (origin, from) = match &node.content {
            Content::Input { field } => {
                let place = match node.index {
                    Index::Layer(i) | Index::Wheel(i) => i.to_string(),
                    _ => String::new(),
                };
                (
                    Origin::Input {
                        field: field.replace("[]", &format!("[{place}]")),
                    },
                    Vec::new(),
                )
            }
            Content::Fixed => (Origin::Fixed, Vec::new()),
            Content::Formula { formula, from } => (self.formula(node, formula, from), from.clone()),
            Content::Sum { sum, terms } => self.sum(id, sum.term, terms),
            Content::Greatest { of } => {
                let list = |set: &dyn Fn(&Node) -> Math| {
                    let of = of.iter().filter_map(|&id| self.node(id)).map(set).collect();
                    let inside = Math::Brackets(Box::new(Math::list(of)));
                    self.set(Math::Row(vec![Math::Upright("max".to_owned()), inside]))
                };
                let origin = Origin::Greatest {
                    shown: list(&own_symbol),
                    inserted: list(&value),
                    same: self.is_same(id) == Some(true),
                };
                (origin, of.clone())
            }
            Content::Numeric { numeric, from } => (
                Origin::Numeric {
                    how: self.text(numeric.how),
                },
                from.clone(),
            ),
        };
        Step {
            symbol: self.set(own_symbol(node)),
            meaning: self.meaning(node.symbol.meaning),
            place: self.place(node.index),
            value: self.set(value(node)),
            si: node.si,
            origin,
            from,
        }
    }

    fn place(&self, place: Index) -> Option<String> {
        match place {
            Index::Layer(i) => {
                let layer = self.language.fill("Layer {} from below", &[&(i + 1).to_string()]);
                Some(match (self.name)(i) {
                    Some(name) => format!("{layer}: {name}"),
                    None => layer,
                })
            }
            Index::Cold => Some(self.text("At the lowest rail temperature (index c)")),
            Index::Hot => Some(self.text("At the highest rail temperature (index h)")),
            _ => None,
        }
    }

    fn formula(&self, node: &Node, formula: &'static Formula, from: &[usize]) -> Origin {
        let arguments: Vec<&Node> = from.iter().filter_map(|&id| self.node(id)).collect();
        Origin::Formula {
            shown: self.set(set_formula(formula, &Arguments(&arguments, &own_symbol))),
            inserted: self.set(set_formula(formula, &Values(&arguments))),
            helpers: self.helpers([formula]),
            same: is_same(node, &arguments),
        }
    }

    /// The formulas that others call, with their own symbols.
    fn helpers(&self, formulas: impl IntoIterator<Item = &'static Formula>) -> Vec<Definition> {
        let mut called: Vec<&'static Formula> = Vec::new();
        for formula in formulas {
            if let Some(expression) = read::expression(formula) {
                find_calls(expression, &mut called);
            }
        }
        let define = |formula: &&'static Formula| {
            let symbols = formula.parameters.iter().map(|p| symbol(p.name, None)).collect();
            let arguments = Math::Brackets(Box::new(Math::list(symbols)));
            Definition {
                symbol: self.set(Math::Row(vec![symbol(formula.result.name, None), arguments])),
                meaning: self.meaning(formula.result.meaning),
                formula: Some(self.set(crate::math::general(formula))),
            }
        };
        called.iter().map(define).collect()
    }

    /// Works the shown formula of a node out again. The formulas of the terms belong to their sum.
    fn is_same(&self, id: usize) -> Option<bool> {
        let node = self.node(id)?;
        let nodes = |ids: &[usize]| ids.iter().filter_map(|&id| self.node(id)).collect::<Vec<&Node>>();
        match &node.content {
            Content::Formula { from, .. } => Some(is_same(node, &nodes(from))),
            Content::Sum { terms, .. } => {
                let sum = nodes(terms).iter().fold(0.0, |sum, term| sum + term.si);
                Some(
                    sum.to_bits() == node.si.to_bits()
                        && self
                            .folded(terms)
                            .0
                            .into_iter()
                            .all(|id| self.is_same(id) != Some(false)),
                )
            }
            Content::Greatest { of } => {
                let greatest = nodes(of).iter().map(|node| node.si).reduce(f64::max)?;
                Some(greatest.to_bits() == node.si.to_bits())
            }
            Content::Input { .. } | Content::Fixed | Content::Numeric { .. } => None,
        }
    }

    /// Everything behind the terms of a sum: first what stands in its table, sums in it unopened, then what comes from
    /// other steps.
    fn folded(&self, terms: &[usize]) -> (BTreeSet<usize>, BTreeSet<usize>) {
        let (mut inside, mut outside) = (BTreeSet::new(), BTreeSet::new());
        let mut open = terms.to_vec();
        while let Some(id) = open.pop() {
            let Some(node) = self.node(id) else { continue };
            if !is_folded(node.index) {
                outside.insert(id);
            } else if inside.insert(id) {
                match &node.content {
                    Content::Formula { from, .. } => open.extend(from),
                    Content::Sum { terms, .. } => outside.extend(self.folded(terms).1),
                    _ => {}
                }
            }
        }
        (inside, outside)
    }

    fn sum(&self, id: usize, term: &'static Formula, terms: &[usize]) -> (Origin, Vec<usize>) {
        let chains: Vec<Vec<Link<'a>>> = terms.iter().map(|&id| self.chain(id)).collect();
        let first: &[Link] = chains.first().map_or(&[], Vec::as_slice);
        // A value from outside gets a column only where the terms take different ones.
        let is_column = |at: usize, link: &Link| {
            link.outside.is_none()
                || chains
                    .iter()
                    .any(|chain| chain.get(at).is_some_and(|l| l.id != link.id))
        };
        let mut columns: Vec<usize> = first
            .iter()
            .enumerate()
            .filter(|(at, link)| is_column(*at, link))
            .map(|(at, _)| at)
            .collect();
        // The number of the sleeper stands in front.
        columns.sort_by_key(|&at| {
            first
                .get(at)
                .is_some_and(|link| link.outside.is_some() || !matches!(link.node.content, Content::Fixed))
        });

        let mut definitions = Vec::new();
        let mut used = Vec::new();
        self.define(first, &columns, &mut definitions, &mut used);

        let place = first.last().map_or(Index::Whole, |link| link.node.index);
        let wheel = |node: &Node| match node.index {
            Index::Wheel(i) => Some(Math::Number((i + 1).to_string())),
            _ => None,
        };
        let mut titles: Vec<Math> = Vec::new();
        titles.extend(
            first
                .last()
                .and_then(|link| wheel(link.node))
                .map(|_| Math::Letter("i".to_owned())),
        );
        titles.extend(columns.iter().filter_map(|&at| first.get(at)).map(running_symbol));

        let shown_rows = notable(&chains);
        let rows = shown_rows.iter().filter_map(|&row| chains.get(row)).map(|chain| {
            let mut row = Vec::new();
            row.extend(chain.last().and_then(|link| wheel(link.node)));
            row.extend(
                columns
                    .iter()
                    .filter_map(|&at| chain.get(at))
                    .map(|link| self.set(value(link.node))),
            );
            row
        });
        let table = Table {
            columns: titles,
            rows: rows.collect(),
            rest: (shown_rows.len() < chains.len()).then(|| {
                let left_out = chains
                    .iter()
                    .enumerate()
                    .filter(|(row, _)| !shown_rows.contains(row));
                let values = left_out
                    .filter_map(|(_, chain)| chain.last())
                    .map(|link| link.node.si);
                Rest {
                    count: chains.len() - shown_rows.len(),
                    sum: self.set(quantity(term.result.kind, values.sum(), Digits::Rounded)),
                }
            }),
        };
        let origin = Origin::Sum {
            shown: self.set(total(term, place)),
            terms: definitions,
            helpers: self.helpers(used),
            table,
            same: self.is_same(id) == Some(true),
        };
        (origin, self.folded(terms).1.into_iter().collect())
    }

    /// The values that make a term, each after those that it depends on. Every term of a sum is made in the same way, so
    /// the chains of all terms have the same links.
    fn chain(&self, term: usize) -> Vec<Link<'a>> {
        let mut chain = Vec::new();
        if let Some(node) = self.node(term) {
            self.follow(term, node.index, None, &mut HashSet::new(), &mut chain);
        }
        chain
    }

    fn follow(
        &self,
        id: usize,
        place: Index,
        parameter: Option<&'a Symbol>,
        seen: &mut HashSet<usize>,
        chain: &mut Vec<Link<'a>>,
    ) {
        let Some(node) = self.node(id) else { return };
        if node.index != place {
            chain.push(Link {
                id,
                node,
                outside: parameter,
            });
            return;
        }
        if !seen.insert(id) {
            return;
        }
        match &node.content {
            Content::Formula { formula, from } => {
                for (&argument, parameter) in from.iter().zip(formula.parameters) {
                    self.follow(argument, place, Some(parameter), seen, chain);
                }
            }
            // A sum inside the term stays closed, but what its terms take from here belongs to this chain.
            Content::Sum { terms, .. } => {
                let inner = terms.first().map(|&term| self.chain(term)).unwrap_or_default();
                for link in inner.iter().filter(|link| link.node.index == place) {
                    self.follow(link.id, place, link.outside, seen, chain);
                }
            }
            _ => {}
        }
        chain.push(Link {
            id,
            node,
            outside: None,
        });
    }

    /// Says what the columns of a table are, and which formulas were used for it.
    fn define(
        &self,
        chain: &[Link<'a>],
        columns: &[usize],
        definitions: &mut Vec<Definition>,
        used: &mut Vec<&'static Formula>,
    ) {
        // The value of a parameter from outside that differs between the terms has the symbol of the parameter.
        let differs: Vec<usize> = columns
            .iter()
            .filter_map(|&at| chain.get(at))
            .filter(|link| link.outside.is_some() && !is_of_wheel(link))
            .map(|link| link.id)
            .collect();
        for link in columns.iter().filter_map(|&at| chain.get(at)) {
            let formula = match &link.node.content {
                Content::Formula { formula, from } => {
                    used.push(formula);
                    let arguments: Vec<&Node> = from.iter().filter_map(|&id| self.node(id)).collect();
                    let place = link.node.index;
                    let differs: Vec<bool> = from.iter().map(|id| differs.contains(id)).collect();
                    let leaves = Running {
                        formula,
                        arguments: &arguments,
                        differs: &differs,
                        place,
                    };
                    Some(set_formula(formula, &leaves))
                }
                Content::Sum { sum, terms } => {
                    let inner = terms.first().map(|&term| self.chain(term)).unwrap_or_default();
                    let columns: Vec<usize> = (0..inner.len())
                        .filter(|&at| {
                            inner
                                .get(at)
                                .is_some_and(|link| link.outside.is_none() || is_of_wheel(link))
                        })
                        .collect();
                    self.define(&inner, &columns, definitions, used);
                    inner.last().map(|link| total(sum.term, link.node.index))
                }
                _ => None,
            };
            let symbol = self.set(running_symbol(link));
            // The wheels are the same below every sleeper.
            if definitions.iter().all(|known| known.symbol != symbol) {
                definitions.push(Definition {
                    symbol,
                    meaning: self.meaning(link.outside.map_or(link.node.symbol.meaning, |p| p.meaning)),
                    formula: formula.map(|formula| self.set(formula)),
                });
            }
        }
    }
}

/// The sum of a term over its index.
fn total(term: &Formula, place: Index) -> Math {
    let over = match place {
        Index::Sleeper(_) => "j",
        _ => "i",
    };
    Math::Row(vec![
        Math::Total(over),
        symbol(term.result.name, running_index(place)),
    ])
}

/// The rows of a table: all of a short one, and the greatest terms of a long one.
fn notable(chains: &[Vec<Link>]) -> Vec<usize> {
    let mut rows: Vec<usize> = (0..chains.len()).collect();
    if rows.len() > MOST_ROWS {
        let size = |&row: &usize| {
            let term = chains.get(row).and_then(|chain| chain.last());
            term.map_or(0.0, |link| link.node.si.abs())
        };
        rows.sort_by(|a, b| size(b).total_cmp(&size(a)));
        rows.truncate(MOST_ROWS);
        rows.sort_unstable();
    }
    rows
}

fn find_calls(expression: &Expression, called: &mut Vec<&'static Formula>) {
    match expression {
        Expression::Law(formula, of) => {
            if !called.contains(formula) {
                called.push(formula);
            }
            of.iter().for_each(|x| find_calls(x, called));
        }
        Expression::Call(_, of) => of.iter().for_each(|x| find_calls(x, called)),
        Expression::Operation(_, a, b) => {
            find_calls(a, called);
            find_calls(b, called);
        }
        Expression::Negative(of) => find_calls(of, called),
        Expression::Number(..) | Expression::Pi | Expression::TwoOverPi | Expression::Symbol(_) => {}
    }
}

/// Whether the shown formula of a node gives its value from the values of its arguments.
fn is_same(node: &Node, arguments: &[&Node]) -> bool {
    let Content::Formula { formula, .. } = &node.content else {
        return false;
    };
    let arguments: Vec<f64> = arguments.iter().map(|node| node.si).collect();
    read::work_out(formula, &arguments).is_some_and(|again| again.to_bits() == node.si.to_bits())
}

fn own_symbol(node: &Node) -> Math {
    symbol(node.symbol.name, index(node.index))
}

/// Whether a value from outside belongs to a wheel. It has a table of its own below another sum.
fn is_of_wheel(link: &Link) -> bool {
    link.outside.is_some() && matches!(link.node.index, Index::Wheel(_))
}

fn running_symbol(link: &Link) -> Math {
    match link.outside {
        Some(parameter) if !is_of_wheel(link) => symbol(parameter.name, None),
        // The number of the sleeper is the index itself.
        _ if matches!(link.node.content, Content::Fixed) => symbol(link.node.symbol.name, None),
        _ => symbol(link.node.symbol.name, running_index(link.node.index)),
    }
}

fn digits(node: &Node) -> Digits {
    match node.content {
        Content::Input { .. } | Content::Fixed => Digits::AsGiven,
        _ => Digits::Rounded,
    }
}

fn value(node: &Node) -> Math {
    quantity(node.symbol.kind, node.si, digits(node))
}

/// A text with a capital letter in front.
#[must_use]
pub fn capitalised(text: &str) -> String {
    let mut letters = text.chars();
    letters
        .next()
        .map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

fn unknown() -> Math {
    Math::Upright("?".to_owned())
}

/// The arguments by their own symbols.
struct Arguments<'a>(&'a [&'a Node], &'a dyn Fn(&Node) -> Math);

impl Leaves for Arguments<'_> {
    fn symbol(&self, place: usize) -> Math {
        self.0.get(place).map_or_else(unknown, |node| (self.1)(node))
    }
    fn in_kmh(&self, place: usize) -> Math {
        self.symbol(place)
    }
}

/// The arguments by their values.
struct Values<'a>(&'a [&'a Node]);

impl Leaves for Values<'_> {
    fn symbol(&self, place: usize) -> Math {
        self.0.get(place).map_or_else(unknown, |node| value(node))
    }
    fn in_kmh(&self, place: usize) -> Math {
        let node = self.0.get(place);
        node.map_or_else(unknown, |node| number(node.si * 3.6, digits(node)))
    }
}

/// The arguments of a term with the running index of the sum.
struct Running<'a> {
    formula: &'static Formula,
    arguments: &'a [&'a Node],
    differs: &'a [bool],
    place: Index,
}

impl Leaves for Running<'_> {
    fn symbol(&self, place: usize) -> Math {
        let Some(node) = self.arguments.get(place) else {
            return unknown();
        };
        if self.differs.get(place) == Some(&true) {
            return symbol(self.formula.parameters.get(place).map_or("?", |p| p.name), None);
        }
        if matches!(node.content, Content::Fixed) && node.index == self.place {
            return symbol(node.symbol.name, None);
        }
        symbol(node.symbol.name, running_index(node.index))
    }
    fn in_kmh(&self, place: usize) -> Math {
        self.symbol(place)
    }
}

/// The equation of a step: symbol, formula, values, result.
#[must_use]
pub fn equation(step: &Step) -> Vec<Math> {
    let mut parts = vec![step.symbol.clone()];
    match &step.origin {
        Origin::Formula { shown, inserted, .. } | Origin::Greatest { shown, inserted, .. } => {
            parts.push(shown.clone());
            parts.push(inserted.clone());
        }
        Origin::Sum { shown, .. } => parts.push(shown.clone()),
        Origin::Input { .. } | Origin::Fixed | Origin::Numeric { .. } => {}
    }
    parts.push(step.value.clone());
    parts
}

/// The parts of an equation on one line.
#[must_use]
pub fn on_one_line(parts: Vec<Math>) -> Math {
    let mut row = Vec::with_capacity(parts.len() * 2);
    for part in parts {
        if !row.is_empty() {
            row.push(Math::Sign(Sign::Equals));
        }
        row.push(part);
    }
    Math::Row(row)
}
