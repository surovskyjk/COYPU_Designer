//! MathML, which web views set by themselves and word processors take from the clipboard.

use serde::ser::{Serialize, SerializeMap, Serializer};

use crate::math::{Math, Sign};

/// An element of MathML. The app makes real elements of it and never reads it as text.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    /// Its name.
    pub tag: &'static str,
    /// Its attributes.
    pub attributes: Vec<(&'static str, String)>,
    /// What it holds.
    pub content: Content,
}

/// What an element holds.
#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    /// Text.
    Text(String),
    /// Other elements.
    Nodes(Vec<Node>),
}

/// Every element name that this module uses. The app accepts no other.
pub const TAGS: [&str; 13] = [
    "math", "mrow", "mi", "mn", "mo", "mtext", "mfrac", "msqrt", "mroot", "msup", "msub", "munder", "mspace",
];

/// Every attribute that this module uses.
pub const ATTRIBUTES: [&str; 8] = [
    "display",
    "alttext",
    "form",
    "fence",
    "lspace",
    "rspace",
    "mathvariant",
    "stretchy",
];

impl Node {
    fn text(tag: &'static str, text: impl Into<String>) -> Self {
        Self {
            tag,
            attributes: Vec::new(),
            content: Content::Text(text.into()),
        }
    }

    fn of(tag: &'static str, nodes: Vec<Self>) -> Self {
        Self {
            tag,
            attributes: Vec::new(),
            content: Content::Nodes(nodes),
        }
    }

    fn with(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.attributes.push((name, value.into()));
        self
    }
}

/// A whole formula. `on_its_own_line` gives fractions and sums their full height.
#[must_use]
pub fn formula(math: &Math, on_its_own_line: bool) -> Node {
    let node = Node::of("math", vec![element(math)]);
    let node = node.with("display", if on_its_own_line { "block" } else { "inline" });
    // For readers of the screen that do not know MathML.
    node.with("alttext", crate::text::write(math))
}

fn sign(sign: Sign) -> Node {
    let operator = |text: &str| Node::text("mo", text);
    match sign {
        Sign::Plus => operator("+"),
        Sign::Minus => operator("−"),
        Sign::Negative => operator("−").with("form", "prefix"),
        // The invisible product sign, with the thin space that is usual in print.
        Sign::Times => operator("\u{2062}")
            .with("lspace", "0.08em")
            .with("rspace", "0.08em"),
        Sign::Dot => operator("·"),
        Sign::Of => operator("\u{2061}").with("lspace", "0").with("rspace", "0"),
        Sign::Slash => operator("/").with("lspace", "0").with("rspace", "0"),
        Sign::Equals => operator("="),
        Sign::Comma => operator(","),
        Sign::Semicolon => operator(";"),
    }
}

fn element(math: &Math) -> Node {
    let pair = |tag, a: &Math, b: &Math| Node::of(tag, vec![element(a), element(b)]);
    let fence = |open: &str, inside: &Math, close: &str| {
        let bracket = |text: &str, form: &str| {
            Node::text("mo", text)
                .with("form", form)
                .with("fence", "true")
                .with("stretchy", "true")
        };
        Node::of(
            "mrow",
            vec![
                bracket(open, "prefix"),
                element(inside),
                bracket(close, "postfix"),
            ],
        )
    };
    match math {
        Math::Row(row) => Node::of("mrow", row.iter().map(element).collect()),
        Math::Letter(text) => Node::text("mi", text.as_str()),
        Math::Upright(text) => Node::text("mi", text.as_str()).with("mathvariant", "normal"),
        Math::Number(digits) => Node::text("mn", digits.as_str()),
        // A narrow space that breaks no line stands between a number and its unit; none before °.
        Math::Unit(unit) => Node::text(
            "mtext",
            if *unit == "°" {
                (*unit).to_owned()
            } else {
                format!("\u{202f}{unit}")
            },
        ),
        Math::Sign(of) => sign(*of),
        Math::Fraction(above, below) => pair("mfrac", above, below),
        Math::Root(2, of) => Node::of("msqrt", vec![element(of)]),
        Math::Root(degree, of) => Node::of("mroot", vec![element(of), Node::text("mn", degree.to_string())]),
        Math::Raised(base, exponent) => pair("msup", base, exponent),
        Math::Lowered(base, index) => pair("msub", base, index),
        Math::Brackets(inside) => fence("(", inside, ")"),
        Math::Bars(inside) => fence("|", inside, "|"),
        Math::Total(index) => Node::of("munder", vec![Node::text("mo", "∑"), Node::text("mi", *index)]),
    }
}

/// The element as text, for the clipboard.
#[must_use]
pub fn write(node: &Node) -> String {
    let mut out = String::new();
    put(node, true, &mut out);
    out
}

fn put(node: &Node, outermost: bool, out: &mut String) {
    out.push('<');
    out.push_str(node.tag);
    if outermost {
        out.push_str(" xmlns=\"http://www.w3.org/1998/Math/MathML\"");
    }
    for (name, value) in &node.attributes {
        out.push(' ');
        out.push_str(name);
        out.push_str("=\"");
        escape(value, out);
        out.push('"');
    }
    out.push('>');
    match &node.content {
        Content::Text(text) => escape(text, out),
        Content::Nodes(nodes) => nodes.iter().for_each(|node| put(node, false, out)),
    }
    out.push_str("</");
    out.push_str(node.tag);
    out.push('>');
}

fn escape(text: &str, out: &mut String) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
}

impl Serialize for Node {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        struct Attributes<'a>(&'a [(&'static str, String)]);
        impl Serialize for Attributes<'_> {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.collect_map(self.0.iter().map(|(name, value)| (name, value)))
            }
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("tag", self.tag)?;
        if !self.attributes.is_empty() {
            map.serialize_entry("attributes", &Attributes(&self.attributes))?;
        }
        match &self.content {
            Content::Text(text) => map.serialize_entry("text", text)?,
            Content::Nodes(nodes) => map.serialize_entry("nodes", nodes)?,
        }
        map.end()
    }
}
