//! The sheets of whole calculations, and the texts in every language.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

use coypu_designer_core::method;
use coypu_designer_sheet::language::Language;
use coypu_designer_sheet::methods;

/// The page finds a method by its calculation and its identifier.
#[test]
fn an_identifier_is_unique_within_its_calculation() {
    for (calculation, methods) in method::BY_CALCULATION {
        for (i, one) in methods.iter().enumerate() {
            assert!(
                methods.iter().skip(i + 1).all(|other| other.id != one.id),
                "{calculation}: {}",
                one.id
            );
        }
    }
}

/// A text without a translation stops this test.
#[test]
fn every_method_is_described_in_every_language() {
    for language in Language::ALL {
        for method in method::all() {
            let described = methods::describe(method, language);
            assert!(!described.title.is_empty() && !described.validity.is_empty());
            assert_eq!(described.laws.len(), method.laws.len());
        }
        for (_, range) in method::ranges() {
            assert!(!language.text(range.reason).is_empty());
        }
    }
}
