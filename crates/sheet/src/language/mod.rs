//! The languages of the calculation sheet.

mod texts;

use std::collections::HashMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

/// A language of the calculation sheet and the app.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    /// English, the language of the texts in the code.
    #[default]
    #[serde(rename = "en")]
    English,
    /// Czech.
    #[serde(rename = "cs")]
    Czech,
    /// German.
    #[serde(rename = "de")]
    German,
}

impl Language {
    /// Every language.
    pub const ALL: [Self; 3] = [Self::English, Self::Czech, Self::German];

    /// The mark between a whole number and its decimals.
    #[must_use]
    pub const fn decimal_mark(self) -> char {
        match self {
            Self::English => '.',
            Self::Czech | Self::German => ',',
        }
    }

    /// A number with the decimal mark of the language, from its digits with a point.
    #[must_use]
    pub fn number(self, digits: &str) -> String {
        digits.replace('.', &self.decimal_mark().to_string())
    }

    /// A text of the program in this language. A text without a translation stays English; a test build stops there.
    #[must_use]
    pub fn text(self, english: &'static str) -> &'static str {
        let found = self.find(english);
        debug_assert!(
            found.is_some() || english.is_empty() || self == Self::English,
            "no translation of \"{english}\""
        );
        found.unwrap_or(english)
    }

    /// A text with values in the places of `{}`.
    #[must_use]
    pub fn fill(self, english: &'static str, values: &[&str]) -> String {
        let mut parts = self.text(english).split("{}");
        let mut out = parts.next().unwrap_or_default().to_owned();
        let mut values = values.iter();
        for part in parts {
            out.push_str(values.next().unwrap_or(&""));
            out.push_str(part);
        }
        out
    }

    /// The translation of a text, where there is one.
    #[must_use]
    pub fn find(self, english: &str) -> Option<&'static str> {
        /// Czech and German by the English text.
        static TRANSLATIONS: LazyLock<HashMap<&'static str, [&'static str; 2]>> = LazyLock::new(|| {
            let pair = |[english, czech, german]: &[&'static str; 3]| (*english, [*czech, *german]);
            texts::TEXTS.iter().map(pair).collect()
        });
        let [czech, german] = TRANSLATIONS.get(english)?;
        match self {
            Self::English => None,
            Self::Czech => Some(czech),
            Self::German => Some(german),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    /// Texts that hold a value hold it in every language, and no text stands here twice.
    #[test]
    fn the_translations_fit_their_texts() {
        let mut known = HashSet::new();
        for texts in texts::TEXTS {
            let [english, others @ ..] = texts;
            assert!(known.insert(english), "twice: {english}");
            for other in others {
                assert_eq!(
                    english.matches("{}").count(),
                    other.matches("{}").count(),
                    "{other}"
                );
                assert!(!other.is_empty() && other != english, "not translated: {english}");
                assert_eq!(english.ends_with('.'), other.ends_with('.'), "{other}");
            }
        }
    }

    #[test]
    fn values_take_their_places() {
        assert_eq!(
            Language::Czech.fill("Layer {} from below", &["2"]),
            "2. vrstva zdola"
        );
        assert_eq!(
            Language::English.fill("Layer {} from below", &["2"]),
            "Layer 2 from below"
        );
        assert_eq!(Language::German.number("0.25"), "0,25");
    }
}
