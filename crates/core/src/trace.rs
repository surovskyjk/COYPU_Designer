//! The record of a calculation: every input, every formula with the values that went into it, and where each value came
//! from. The calculation is written once for any [`Recorder`]; with [`Off`] nothing is recorded and nothing is lost in
//! speed, so the recorded numbers are the calculated ones by construction.

use alloc::vec::Vec;

use crate::formula::{Formula, Numeric, Sum, Symbol};
use crate::units::{Kind, Quantity};

/// A value with the place in the record where it was made.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Traced<Q> {
    /// The value.
    pub value: Q,
    /// The number of its node in the [`Trace`].
    pub node: usize,
}

/// Which of several equal things a step belongs to. Layers and wheels count from 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Index {
    /// The calculation as a whole.
    #[default]
    Whole,
    /// A layer, from the bottom.
    Layer(usize),
    /// A wheel, in the order of the input.
    Wheel(usize),
    /// A sleeper beside the most loaded one, which is 0.
    Sleeper(i32),
    /// A wheel, for the load of a sleeper.
    SleeperWheel(i32, usize),
    /// The lowest rail temperature.
    Cold,
    /// The highest rail temperature.
    Hot,
}

/// What a node of the record holds.
#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    /// A value of the user.
    Input {
        /// Its field in the exchange format; `[]` stands for the index of the node.
        field: &'static str,
    },
    /// A value that the program fixes.
    Fixed,
    /// A formula.
    Formula {
        /// The formula.
        formula: &'static Formula,
        /// The nodes of its arguments, in their order.
        from: Vec<usize>,
    },
    /// A sum.
    Sum {
        /// The sum.
        sum: &'static Sum,
        /// The nodes of its terms, in the order in which they were added.
        terms: Vec<usize>,
    },
    /// The greatest of several values.
    Greatest {
        /// Their nodes.
        of: Vec<usize>,
    },
    /// A value found by numbers.
    Numeric {
        /// How.
        numeric: &'static Numeric,
        /// The nodes that it depends on.
        from: Vec<usize>,
    },
}

/// One node of the record.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    /// The symbol here, which can be another one than that of the formula.
    pub symbol: Symbol,
    /// What it belongs to.
    pub index: Index,
    /// The value in SI units.
    pub si: f64,
    /// Where it comes from.
    pub content: Content,
}

/// Records a calculation, or does not.
pub trait Recorder {
    /// Whether anything is recorded.
    const ON: bool;
    /// Records a value that a formula, a sum, a search or an integral gave.
    fn record<Q: Quantity>(&mut self, value: Q, content: impl FnOnce() -> Content) -> Traced<Q>;
    /// Records a value with its own symbol: an input, a fixed value or the greatest of several.
    fn name<Q: Quantity>(
        &mut self,
        name: &'static str,
        meaning: &'static str,
        value: Q,
        content: impl FnOnce() -> Content,
    ) -> Traced<Q>;
    /// Gives a recorded value another symbol and meaning.
    fn call<Q>(&mut self, value: Traced<Q>, name: &'static str, meaning: &'static str) -> Traced<Q>;
    /// What the next nodes belong to.
    fn at(&mut self, index: Index);
    /// Marks a value as a result. The key is the last part of the one in the exchange format.
    fn result<Q>(&mut self, key: &'static str, value: Traced<Q>);

    /// Records a value of the user.
    fn input<Q: Quantity>(
        &mut self,
        name: &'static str,
        meaning: &'static str,
        field: &'static str,
        value: Q,
    ) -> Traced<Q> {
        self.name(name, meaning, value, || Content::Input { field })
    }
}

/// Records nothing.
#[derive(Clone, Copy, Debug, Default)]
pub struct Off;

impl Recorder for Off {
    const ON: bool = false;

    fn record<Q: Quantity>(&mut self, value: Q, _: impl FnOnce() -> Content) -> Traced<Q> {
        Traced { value, node: 0 }
    }
    fn name<Q: Quantity>(
        &mut self,
        _: &'static str,
        _: &'static str,
        value: Q,
        _: impl FnOnce() -> Content,
    ) -> Traced<Q> {
        Traced { value, node: 0 }
    }
    fn call<Q>(&mut self, value: Traced<Q>, _: &'static str, _: &'static str) -> Traced<Q> {
        value
    }
    fn at(&mut self, _: Index) {}
    fn result<Q>(&mut self, _: &'static str, _: Traced<Q>) {}
}

/// The record of one calculation.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trace {
    /// The nodes. Each one depends on earlier nodes only.
    pub nodes: Vec<Node>,
    /// The results: key, index and node.
    pub results: Vec<(&'static str, Index, usize)>,
    index: Index,
}

impl Trace {
    fn push<Q: Quantity>(&mut self, symbol: Symbol, value: Q, content: Content) -> Traced<Q> {
        self.nodes.push(Node {
            symbol,
            index: self.index,
            si: value.si(),
            content,
        });
        Traced {
            value,
            node: self.nodes.len() - 1,
        }
    }

    /// The node of a result.
    #[must_use]
    pub fn result_node(&self, key: &str, index: Index) -> Option<usize> {
        self.results
            .iter()
            .find(|(name, at, _)| *name == key && *at == index)
            .map(|&(_, _, node)| node)
    }
}

impl Recorder for Trace {
    const ON: bool = true;

    fn record<Q: Quantity>(&mut self, value: Q, content: impl FnOnce() -> Content) -> Traced<Q> {
        let content = content();
        let symbol = match &content {
            Content::Formula { formula, .. } => formula.result,
            Content::Sum { sum, .. } => sum.result,
            Content::Numeric { numeric, .. } => numeric.result,
            // These have no symbol of their own; `name` gives them one.
            Content::Input { .. } | Content::Fixed | Content::Greatest { .. } => Symbol {
                name: "x",
                meaning: "",
                kind: Q::KIND,
            },
        };
        self.push(symbol, value, content)
    }

    fn name<Q: Quantity>(
        &mut self,
        name: &'static str,
        meaning: &'static str,
        value: Q,
        content: impl FnOnce() -> Content,
    ) -> Traced<Q> {
        let kind: Kind = Q::KIND;
        self.push(Symbol { name, meaning, kind }, value, content())
    }

    fn call<Q>(&mut self, value: Traced<Q>, name: &'static str, meaning: &'static str) -> Traced<Q> {
        if let Some(node) = self.nodes.get_mut(value.node) {
            node.symbol.name = name;
            node.symbol.meaning = meaning;
        }
        value
    }

    fn at(&mut self, index: Index) {
        self.index = index;
    }

    fn result<Q>(&mut self, key: &'static str, value: Traced<Q>) {
        self.results.push((key, self.index, value.node));
    }
}

/// A sum while its terms are added.
pub(crate) struct Adding<Q> {
    sum: &'static Sum,
    value: Q,
    terms: Vec<usize>,
}

impl<Q: Quantity + core::ops::Add<Output = Q>> Adding<Q> {
    pub(crate) fn new(sum: &'static Sum) -> Self {
        Self {
            sum,
            value: Q::from_si(0.0),
            terms: Vec::new(),
        }
    }

    pub(crate) fn add<R: Recorder>(&mut self, _: &R, term: Traced<Q>) {
        self.value = self.value + term.value;
        if R::ON {
            self.terms.push(term.node);
        }
    }

    pub(crate) fn done<R: Recorder>(self, recorder: &mut R) -> Traced<Q> {
        let Self { sum, value, terms } = self;
        recorder.record(value, || Content::Sum { sum, terms })
    }
}
