//! The examples with known results that the app shows to the user.
#![allow(clippy::unwrap_used, clippy::panic, missing_docs)]

use std::collections::{BTreeSet, HashSet};

use coypu_designer_exchange::{examples, work_out_examples, Group};
use coypu_designer_sheet::language::Language;
use serde_json::json;

#[test]
fn every_example_gives_its_known_results() {
    for language in Language::ALL {
        for example in work_out_examples(language).unwrap() {
            for comparison in &example.comparisons {
                assert!(comparison.passed, "{}: {comparison:?}", example.id);
            }
            assert!(example.passed);
        }
    }
}

/// A published example names its source; an easy one says how to get the numbers without the program.
#[test]
fn an_example_says_where_its_results_come_from() {
    let mut ids = HashSet::new();
    for example in work_out_examples(Language::Czech).unwrap() {
        assert!(ids.insert(example.id.clone()), "{}", example.id);
        assert_eq!(
            example.source.is_some(),
            example.group == Group::Published,
            "{}",
            example.id
        );
        assert_eq!(
            example.hint.is_some(),
            example.group == Group::Easy,
            "{}",
            example.id
        );
    }
}

/// An input that the source does not give is marked, and the compared results stay the same whatever it is.
#[test]
fn what_is_chosen_here_does_not_change_the_compared_results() {
    for example in examples().unwrap() {
        let given = example.work_out(Language::English).comparisons;
        for pointer in &example.chosen {
            let mut other = example.clone();
            let place = other
                .item
                .pointer_mut(pointer)
                .unwrap_or_else(|| panic!("{}: {pointer}", example.id));
            let number = if place.is_object() {
                &mut place["value"]
            } else {
                place
            };
            // A little less, and one step down where the value is zero.
            let value = number.as_f64().unwrap();
            *number = json!(if value.abs() > 0.0 {
                value * 0.999
            } else {
                value - 1.0
            });
            let changed = other.work_out(Language::English).comparisons;
            for (given, changed) in given.iter().zip(changed) {
                // A factor that is multiplied and divided away can move the last digit.
                let share = changed.calculated.unwrap() / given.calculated.unwrap() - 1.0;
                assert!(
                    share.abs() < 1e-14,
                    "{}: {pointer} changes {}",
                    example.id,
                    given.result
                );
            }
        }
    }
}

/// Each method and each way to give a value has an example, or stands here with the reason why not.
#[test]
fn the_examples_cover_the_methods() {
    let mut used = BTreeSet::new();
    for example in examples().unwrap() {
        for pointer in [
            "/substructure/method/type",
            "/track/foundation/type",
            "/track/under_ballast/type",
            "/track/dynamic/type",
            "/welded_rail/neutral/type",
            "/welded_rail/resistance/type",
        ] {
            if let Some(kind) = example.item.pointer(pointer) {
                used.insert(format!("{pointer} {}", kind.as_str().unwrap()));
            }
        }
    }
    let all = [
        "/substructure/method/type ivanov",
        "/substructure/method/type layered_elastic",
        "/substructure/method/type odemark",
        "/track/dynamic/type eisenmann",
        "/track/dynamic/type given",
        "/track/foundation/type bedding_modulus",
        "/track/foundation/type support_stiffness",
        "/track/foundation/type track_modulus",
        "/track/under_ballast/type load_spread",
        "/welded_rail/neutral/type given",
        "/welded_rail/neutral/type tensioning",
        "/welded_rail/resistance/type constant",
        // No example with printed or round numbers was found for these two. The core compares them with a second method:
        // "/track/under_ballast/type boussinesq", "/welded_rail/resistance/type elastic_plastic".
    ];
    assert_eq!(used.iter().map(String::as_str).collect::<Vec<_>>(), all);
}
