//! The steps of the calculations and the documents made of them.
#![allow(clippy::unwrap_used, clippy::panic, clippy::float_cmp, missing_docs)]

mod common;

use std::collections::BTreeSet;

use common::{every_kind, substructures, tracks, welded_rails, work, LANGUAGES};
use coypu_designer_exchange::document::{of_calculation, of_input, Form};
use coypu_designer_exchange::{
    evaluate_work, from_input, read_input, sheets, CalculationFile, CalculationSheet, Source,
};
use coypu_designer_sheet::language::Language;
use coypu_designer_sheet::math::Math;
use coypu_designer_sheet::mathml;
use coypu_designer_sheet::steps::{equation, Origin};
use serde_json::{json, Value};

const ID: &str = "0f8fad5b-d9cb-469f-a165-70867728950e";

/// What a user reads is what was calculated: for every method, every option and every language.
#[test]
fn every_shown_formula_gives_the_calculated_number() {
    for value in every_kind() {
        for language in LANGUAGES {
            for sheet in sheets(&work(&value), language).unwrap() {
                for step in &sheet.steps {
                    assert_ne!(step.origin.is_same(), Some(false), "{} in {value}", step.meaning);
                }
                assert!(sheet.same);
            }
        }
    }
}

#[test]
fn every_result_has_its_step() {
    for value in every_kind() {
        let work = work(&value);
        let outcome = evaluate_work(&work, Language::English).unwrap();
        let sheets = sheets(&work, Language::English).unwrap();
        assert_eq!(outcome.calculations.len(), sheets.len());
        for (calculation, sheet) in outcome.calculations.iter().zip(&sheets) {
            assert_eq!(calculation.kind, sheet.kind);
            let methods: Vec<_> = calculation
                .methods
                .iter()
                .map(|method| method.id.as_str())
                .collect();
            assert_eq!(
                methods,
                sheet.methods.iter().map(|method| method.id).collect::<Vec<_>>()
            );
            // The steps follow the calculation, the results what a reader looks for first.
            let results: BTreeSet<_> = calculation.results.iter().map(|item| item.key.as_str()).collect();
            let steps: BTreeSet<_> = sheet.results.iter().map(|found| found.key.as_str()).collect();
            assert_eq!(results, steps, "in {value}");
        }
    }
}

#[test]
fn a_step_depends_on_earlier_steps_only() {
    for value in every_kind() {
        for sheet in sheets(&work(&value), Language::English).unwrap() {
            for (i, step) in sheet.steps.iter().enumerate() {
                assert!(
                    step.from.iter().all(|&from| from < i),
                    "{} in {value}",
                    step.meaning
                );
                let calculated = !matches!(step.origin, Origin::Input { .. } | Origin::Fixed);
                assert_eq!(calculated, !step.from.is_empty(), "{} in {value}", step.meaning);
            }
        }
    }
}

/// Every value that the user gave is a step, and says which field it is.
#[test]
fn the_steps_name_the_fields_of_the_input() {
    for value in every_kind() {
        for sheet in sheets(&work(&value), Language::English).unwrap() {
            for step in &sheet.steps {
                let Origin::Input { field } = &step.origin else {
                    continue;
                };
                let pointer = format!(
                    "/{}/{}",
                    sheet.kind,
                    field.replace(['.', '['], "/").replace(']', "")
                );
                assert!(value.pointer(&pointer).is_some(), "{pointer} is not in {value}");
            }
        }
    }
}

fn all_math(sheet: &CalculationSheet) -> Vec<Math> {
    let mut all = Vec::new();
    for step in &sheet.steps {
        all.extend([step.symbol.clone(), step.value.clone()]);
        all.extend(equation(step));
        let definitions = match &step.origin {
            Origin::Formula { helpers, .. } => helpers.clone(),
            Origin::Sum {
                terms,
                helpers,
                table,
                ..
            } => {
                all.extend(table.columns.iter().chain(table.rows.iter().flatten()).cloned());
                [terms.clone(), helpers.clone()].concat()
            }
            _ => Vec::new(),
        };
        for definition in definitions {
            all.push(definition.symbol);
            all.extend(definition.formula);
        }
    }
    for law in sheet.methods.iter().flat_map(|method| &method.laws) {
        all.push(law.symbol.clone());
        all.extend(law.formula.clone());
        all.extend(law.symbols.iter().map(|symbol| symbol.symbol.clone()));
    }
    all
}

/// The view makes no other tags than these, so nothing that a user typed can become a part of the page.
#[test]
fn the_formulas_use_known_tags_only() {
    fn check(node: &Value) -> usize {
        assert!(mathml::TAGS.contains(&node["tag"].as_str().unwrap()), "{node}");
        for name in node["attributes"]
            .as_object()
            .into_iter()
            .flat_map(|attributes| attributes.keys())
        {
            assert!(mathml::ATTRIBUTES.contains(&name.as_str()), "{node}");
        }
        assert!(node["text"].is_string() != node["nodes"].is_array(), "{node}");
        1 + node["nodes"]
            .as_array()
            .into_iter()
            .flatten()
            .map(check)
            .sum::<usize>()
    }
    for value in every_kind() {
        for sheet in sheets(&work(&value), Language::Czech).unwrap() {
            for math in all_math(&sheet) {
                let math = serde_json::to_value(&math).unwrap();
                assert!(check(&math["mathml"]) > 1);
                assert_balanced(math["latex"].as_str().unwrap());
            }
        }
    }
}

/// Every group and every pair of brackets of the LaTeX text is closed in order.
fn assert_balanced(latex: &str) {
    let mut open = Vec::new();
    let mut rest = latex;
    while let Some(c) = rest.chars().next() {
        if let Some(after) = rest.strip_prefix("\\left") {
            open.push("\\right");
            rest = &after[1..];
            continue;
        }
        if let Some(after) = rest.strip_prefix("\\right") {
            assert_eq!(open.pop(), Some("\\right"), "{latex}");
            rest = &after[1..];
            continue;
        }
        match c {
            '\\' => {
                rest = &rest[1..];
                let next = rest.chars().next().unwrap().len_utf8();
                rest = &rest[next..];
                continue;
            }
            '{' => open.push("}"),
            '}' => assert_eq!(open.pop(), Some("}"), "{latex}"),
            _ => {}
        }
        rest = &rest[c.len_utf8()..];
    }
    assert!(open.is_empty(), "{latex}");
}

fn whole() -> Value {
    let mut whole = substructures().pop().unwrap();
    whole["track"] = tracks().pop().unwrap()["track"].take();
    whole["welded_rail"] = welded_rails().pop().unwrap()["welded_rail"].take();
    whole["limits"] = json!([
        {"result": "track.rail_foot_stress", "kind": "max", "limit": {"value": 150, "unit": "N/mm2"}},
        {"result": "track.rail_deflection", "kind": "max", "limit": {"value": 1.5, "unit": "mm"},
         "source": "Číslo 100 % & {x}_y ~ ^ \\ $ # \u{1F682}"},
    ]);
    whole
}

/// A calculation file with these items.
fn file(items: impl IntoIterator<Item = Value>) -> CalculationFile {
    let mut file = CalculationFile::new(ID.to_owned(), "Trať & most".to_owned());
    let item = |mut value: Value| {
        value["name"] = json!("Kolej č. 1 # 100 % {a}_b");
        serde_json::from_value(value).unwrap()
    };
    file.items = items.into_iter().map(item).collect();
    file
}

/// A LaTeX document of every method in every language. `COYPU_WRITE_SHEETS=<folder>` writes them, so that they can be
/// compiled, which the tests on the build server do.
#[test]
fn the_documents_are_whole_in_every_language() {
    let file = file(every_kind().into_iter().step_by(7).chain([whole()]));
    let saved = Source {
        name: "trať_1 [2].coypud".to_owned(),
        sha256: "0".repeat(64),
    };
    for (language, name) in LANGUAGES.into_iter().zip(["en", "cs", "de"]) {
        for (form, extension) in [(Form::Latex, "tex"), (Form::Markdown, "md")] {
            let text = of_calculation(&file, Some(&saved), form, language).unwrap();
            assert!(text.contains(ID) && text.contains(&saved.sha256));
            let is_formula =
                |line: &str| line.contains('$') || line.contains("&=") || line.contains("&\\quad");
            let mut words = text
                .lines()
                .filter(|line| form == Form::Markdown && !is_formula(line));
            assert_eq!(
                words.find(|line| line.contains("{}")),
                None,
                "a text without its value"
            );
            if let Some(folder) = std::env::var_os("COYPU_WRITE_SHEETS") {
                let path = std::path::Path::new(&folder).join(format!("sheet-{name}.{extension}"));
                std::fs::write(path, &text).unwrap();
            }
        }
    }
}

/// An input document of Builder gives the same sheets as the calculation made from it.
#[test]
fn an_input_document_gives_the_same_steps() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/track-section.input.json"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let file = from_input(&text, ID.to_owned(), "Example".to_owned(), None).unwrap();
    for form in [Form::Latex, Form::Markdown] {
        let of_input = of_input(&read_input(&text).unwrap(), form, Language::English).unwrap();
        let of_file = of_calculation(&file, None, form, Language::English).unwrap();
        // The lines about the origin differ, what follows the first part's name does not.
        let steps = |text: &str| text[text.find("Track 1, open line").unwrap()..].to_owned();
        assert_eq!(steps(&of_input), steps(&of_file));
        assert!(of_input.contains("5f0c1d2e3b4a49788796a5b4c3d2e1f0"));
    }
}

#[test]
fn every_document_says_that_a_qualified_person_must_check_it() {
    for form in [Form::Latex, Form::Markdown] {
        let text = of_calculation(&file([whole()]), None, form, Language::English).unwrap();
        assert!(text.contains(coypu_designer_exchange::NOTICE));
        assert!(text.contains("are not calculated"));
    }
}

/// A document of a part of the calculation could be taken for the whole.
#[test]
fn a_refused_or_unfinished_part_gives_no_document() {
    let mut refused = whole();
    refused["track"]["ballast_thickness"]["value"] = json!(9);
    refused["welded_rail"]["rail"]["area"]["value"] = json!(1);
    let mut unfinished = whole();
    unfinished["track"].as_object_mut().unwrap().remove("wheels");
    for language in LANGUAGES {
        let paths = |items: Vec<Value>| -> Vec<String> {
            let refusals = of_calculation(&file(items), None, Form::Latex, language).unwrap_err();
            refusals.into_iter().map(|refusal| refusal.path).collect()
        };
        assert_eq!(
            paths(vec![whole(), refused.clone()]),
            [
                "items[1].track.ballast_thickness",
                "items[1].welded_rail.rail.area"
            ]
        );
        assert_eq!(
            paths(vec![unfinished.clone(), whole()]),
            ["items[0].track.wheels"]
        );
    }
}
