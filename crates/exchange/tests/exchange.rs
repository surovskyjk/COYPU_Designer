//! The exchange format: examples, schemas, refusals, fingerprints and the review.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp,
    missing_docs
)]

use std::fs;
use std::path::PathBuf;

use coypu_designer_exchange::document::{of_calculation, Form};
use coypu_designer_exchange::{
    compare, evaluate, file_sha256, from_input, read_input, read_result, report, schema, ResultDocument,
    Source, State, Status,
};
use coypu_designer_sheet::language::Language;
use serde_json::{json, Value};

const EXAMPLES: [&str; 2] = ["track-section", "two-designs-not-passed"];

fn example_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name)
}

fn example(name: &str) -> String {
    fs::read_to_string(example_path(&format!("{name}.input.json"))).unwrap()
}

fn example_value(name: &str) -> Value {
    serde_json::from_str(&example(name)).unwrap()
}

fn run(text: &str) -> ResultDocument {
    evaluate(&read_input(text).unwrap()).unwrap()
}

/// All refusals of a document, whether it falls at reading or at calculating.
fn refusals(text: &str) -> Vec<String> {
    let outcome = read_input(text).and_then(|input| evaluate(&input));
    outcome
        .expect_err("the document should be refused")
        .iter()
        .map(ToString::to_string)
        .collect()
}

fn validator(schema: &str) -> jsonschema::Validator {
    jsonschema::validator_for(&serde_json::from_str(schema).unwrap()).unwrap()
}

fn assert_valid(validator: &jsonschema::Validator, value: &Value) {
    let errors: Vec<_> = validator
        .iter_errors(value)
        .map(|e| format!("{}: {e}", e.instance_path()))
        .collect();
    assert!(errors.is_empty(), "{errors:#?}");
}

// ------------------------------------------------------------------------------------ examples and schemas

/// The results of the examples are committed. They must come out the same to the last digit, on every system.
/// After an intended change: `COYPU_UPDATE_EXAMPLES=1 cargo test -p coypu-designer-exchange`, then read the diff.
#[test]
fn the_examples_give_the_committed_results() {
    for name in EXAMPLES {
        let result = run(&example(name));
        let json = serde_json::to_string_pretty(&result).unwrap() + "\n";
        for (file, text) in [
            (format!("{name}.result.json"), json),
            (format!("{name}.report.md"), report::markdown(&result)),
        ] {
            assert_committed(&file, &text);
        }
    }
    // The same as a calculation file of this program, with every formula in LaTeX and in Markdown.
    let source = Source {
        name: "track-section.input.json".to_owned(),
        sha256: file_sha256(example("track-section").as_bytes()),
    };
    let id = "6f1d8c52-0b7e-4c1a-9a53-2f4e8d7c6b5a".to_owned();
    let calculation = from_input(
        &example("track-section"),
        id,
        "Example line".to_owned(),
        Some(source),
    )
    .unwrap();
    let text = calculation.write().unwrap();
    assert_committed("track-section.coypud", &text);
    let saved = Source {
        name: "track-section.coypud".to_owned(),
        sha256: file_sha256(text.as_bytes()),
    };
    for (form, ending) in [(Form::Latex, "tex"), (Form::Markdown, "md")] {
        let sheet = of_calculation(&calculation, Some(&saved), form, Language::English).unwrap();
        assert_committed(&format!("track-section.sheet.{ending}"), &sheet);
    }
}

fn assert_committed(file: &str, text: &str) {
    let path = example_path(file);
    if std::env::var_os("COYPU_UPDATE_EXAMPLES").is_some() {
        fs::write(&path, text).unwrap();
    }
    assert!(
        fs::read_to_string(&path).unwrap() == text,
        "{file} differs from what the program writes"
    );
}

#[test]
fn the_examples_and_their_results_match_the_schemas() {
    let (input, result) = (validator(schema::INPUT), validator(schema::RESULT));
    for name in EXAMPLES {
        assert_valid(&input, &example_value(name));
        let document = run(&example(name));
        let value = serde_json::to_value(&document).unwrap();
        assert_valid(&result, &value);
        assert_eq!(
            read_result(&value.to_string()).unwrap(),
            document,
            "a result survives writing and reading"
        );
    }
}

#[test]
fn every_result_is_a_finite_number() {
    for name in EXAMPLES {
        for element in run(&example(name)).elements {
            for item in element
                .calculations
                .iter()
                .flat_map(|calculation| &calculation.results)
            {
                assert!(item.value.value.is_finite(), "{}", item.key);
            }
        }
    }
}

// --------------------------------------------------------------------------------------------- refusals

/// Changes the first example at a JSON pointer.
fn changed(pointer: &str, value: Value) -> Value {
    let mut document = example_value("track-section");
    let (parent, member) = pointer.rsplit_once('/').unwrap();
    let parent = document.pointer_mut(parent).unwrap();
    match parent {
        Value::Object(members) => {
            members.insert(member.to_owned(), value);
        }
        Value::Array(items) => items[member.parse::<usize>().unwrap()] = value,
        _ => panic!("{pointer} has no parent"),
    }
    document
}

/// What the schema refuses, the program refuses too, with the path of the field.
#[test]
fn malformed_documents_are_refused_by_the_schema_and_the_program() {
    let schema = validator(schema::INPUT);
    let e = "/elements/0";
    for (pointer, value, expected) in [
        (
            "/format".to_owned(),
            json!("coypu-references"),
            "format: \"coypu-references\" given where",
        ),
        (
            "/version".to_owned(),
            json!(2),
            "version: this program reads version 1, the document has 2",
        ),
        (
            "/colour".to_owned(),
            json!("red"),
            "colour: unknown field `colour`",
        ),
        ("/project/revision".to_owned(), json!(-1), "project.revision: "),
        ("/elements".to_owned(), json!([]), "elements: 0 elements given"),
        (
            format!("{e}/id"),
            json!("9B2F6C1E8D7A4B3C9E0F1A2B3C4D5E6F"),
            "elements[0].id: an id is 32 lowercase",
        ),
        (
            format!("{e}/id"),
            json!("9b2f6c1e-8d7a-4b3c-9e0f-1a2b3c4d5e6f"),
            "without its dashes",
        ),
        (
            format!("{e}/name"),
            json!(null),
            "elements[0].name: null is not accepted",
        ),
        (
            format!("{e}/name"),
            json!("x".repeat(201)),
            "elements[0].name: 201 characters",
        ),
        (
            format!("{e}/alignment/station_end_m"),
            json!(1e9),
            "elements[0].alignment: the stations",
        ),
        (
            format!("{e}/substructure/subgrade_modulus/unit"),
            json!("mm"),
            "\"mm\" is not a unit of pressure",
        ),
        (
            format!("{e}/substructure/subgrade_modulus/value"),
            json!("20"),
            "subgrade_modulus.value: invalid type",
        ),
        (
            format!("{e}/substructure/subgrade_modulus"),
            json!(20),
            "elements[0].substructure.subgrade_modulus: ",
        ),
        (
            format!("{e}/substructure/method/type"),
            json!("guess"),
            "substructure.method.type: unknown variant `guess`",
        ),
        (
            format!("{e}/substructure/layers_from_bottom/0/key"),
            json!("Sub ballast"),
            "layers_from_bottom[0].key: ",
        ),
        (
            format!("{e}/track/under_ballast/angle"),
            json!({"value": 40, "unit": "deg"}),
            "unknown field `angle`",
        ),
        (
            format!("{e}/track/wheels"),
            json!([]),
            "elements[0].track.wheels: 0 wheels given",
        ),
        (
            format!("{e}/limits/0/kind"),
            json!("about"),
            "limits[0].kind: unknown variant `about`",
        ),
        (
            format!("{e}/limits/0/limit/value"),
            json!(0),
            "limits[0]: the limit 0 MPa must be above zero",
        ),
    ] {
        let document = changed(&pointer, value);
        assert!(!schema.is_valid(&document), "the schema accepts {pointer}");
        let messages = refusals(&document.to_string());
        assert!(
            messages.iter().any(|message| message.contains(expected)),
            "{pointer}: {messages:#?}"
        );
    }
}

/// The files a document was made from travel to the result and make no result out of date.
#[test]
fn the_source_files_are_named_without_their_folders() {
    let (input, result) = (validator(schema::INPUT), validator(schema::RESULT));
    let sha256 = "0123456789abcdef".repeat(4);
    let with = |name: &str, sha256: &str| {
        let mut document = example_value("track-section");
        document["sources"] = json!([{"name": name, "sha256": sha256}]);
        document
    };
    let named = with("trať | 1.coypub", &sha256);
    assert_valid(&input, &named);
    let document = run(&named.to_string());
    let value = serde_json::to_value(&document).unwrap();
    assert_valid(&result, &value);
    assert_eq!(value["sources"], named["sources"]);
    assert_eq!(read_result(&value.to_string()).unwrap(), document);
    assert_eq!(
        document.input_fingerprint,
        run(&example("track-section")).input_fingerprint
    );
    assert!(report::markdown(&document).contains("| Made from | trať \\| 1.coypub, SHA-256 `0123"));

    for (name, sha256, expected) in [
        (
            "C:\\Users\\x\\a.xml",
            sha256.as_str(),
            "sources[0].name: the name of a file",
        ),
        ("home/a.xml", &sha256, "sources[0].name: the name of a file"),
        ("", &sha256, "sources[0].name: the name of a file"),
        ("a\u{1b}.xml", &sha256, "sources[0].name: the name of a file"),
        ("a.xml", &sha256.to_uppercase(), "sources[0].sha256: a SHA-256"),
        ("a.xml", "0123", "sources[0].sha256: a SHA-256"),
    ] {
        let document = with(name, sha256);
        assert!(!input.is_valid(&document), "the schema accepts {name:?} {sha256}");
        assert!(refusals(&document.to_string())[0].starts_with(expected));
    }
}

/// What a schema cannot say.
#[test]
fn contradictions_are_refused_by_the_program() {
    let e = "/elements/0";
    for (pointer, value, expected) in [
        (
            format!("{e}/alignment/station_start_m"),
            json!(1450.0),
            "the first must be below the last",
        ),
        (
            format!("{e}/substructure/layers_from_bottom/1/key"),
            json!("sub_ballast"),
            "an earlier layer has the same key",
        ),
        (
            format!("{e}/substructure/subgrade_modulus/value"),
            json!(20e6),
            "subgrade_modulus: 20000000 MPa is outside",
        ),
        (
            format!("{e}/limits/1"),
            json!({"result": "substructure.equivalent_modulus.sub_ballast", "kind": "min",
                "limit": {"value": 50, "unit": "MPa"}}),
            "limits[1]: an earlier limit",
        ),
        (
            format!("{e}/limits/0/result"),
            json!("track.speed"),
            "\"track.speed\" is not a result of this element; it has",
        ),
        (
            format!("{e}/limits/0/result"),
            json!("welded_rail.neutral_temperature"),
            "cannot have a limit",
        ),
        (
            format!("{e}/limits/0/limit/unit"),
            json!("mm"),
            "limits[0]: \"mm\" is not a unit of pressure",
        ),
    ] {
        let messages = refusals(&changed(&pointer, value).to_string());
        assert!(
            messages.iter().any(|message| message.contains(expected)),
            "{pointer}: {messages:#?}"
        );
    }
    let mut twice = example_value("track-section");
    let element = twice["elements"][0].clone();
    twice["elements"].as_array_mut().unwrap().push(element);
    assert!(refusals(&twice.to_string())[0].starts_with("elements[1]: an earlier element has the same id"));
    let mut empty = example_value("track-section");
    for calculation in ["substructure", "track", "welded_rail"] {
        empty["elements"][0].as_object_mut().unwrap().remove(calculation);
    }
    assert!(refusals(&empty.to_string())[0].contains("nothing to calculate"));
}

#[test]
fn text_that_is_not_a_clean_document_is_refused() {
    let text = example("track-section");
    assert!(refusals("{").first().unwrap().contains("not valid JSON"));
    assert!(refusals(&format!("{text} x"))[0].contains("not valid JSON"));
    assert!(refusals("[1]")[0].starts_with("format: missing"));
    let doubled = text.replacen(
        "\"plate_diameter\"",
        "\"subgrade_modulus\": {\"value\": 9, \"unit\": \"MPa\"}, \"plate_diameter\"",
        1,
    );
    assert!(
        refusals(&doubled)[0].contains("duplicate field `subgrade_modulus`"),
        "{:?}",
        refusals(&doubled)
    );
    let endless = text.replacen("\"value\": 70,", "\"value\": 1e999,", 1);
    assert!(endless != text && refusals(&endless)[0].contains("not valid JSON"));
    assert!(
        read_input(&format!("\u{feff}{text}")).is_ok(),
        "a byte order mark is accepted"
    );
}

#[test]
fn all_refused_fields_are_named_at_once_and_nothing_is_calculated() {
    let mut document = example_value("two-designs-not-passed");
    document["elements"][0]["substructure"]["subgrade_modulus"]["value"] = json!(0);
    document["elements"][2]["track"]["dynamic"]["rail"] = json!(9);
    document["elements"][2]["welded_rail"]["rail_length"]["value"] = json!(100);
    let messages = refusals(&document.to_string());
    assert_eq!(messages.len(), 3, "{messages:#?}");
    assert!(messages[0].starts_with("elements[0].substructure.subgrade_modulus: 0 MPa is outside"));
    assert!(messages[1].starts_with("elements[2].track.dynamic.rail: 9 is outside the valid range 1 to 5"));
    assert!(messages[2].starts_with("elements[2].welded_rail.rail_length: 100.0 m is shorter than two"));
}

// ------------------------------------------------------------------------------------------ fingerprints

#[test]
fn results_carry_the_ids_and_go_out_of_date_one_by_one() {
    let document = example_value("two-designs-not-passed");
    let result = run(&document.to_string());
    let states = |changed: &Value| -> Vec<State> {
        compare(&read_input(&changed.to_string()).unwrap(), &result)
            .iter()
            .map(|e| e.state)
            .collect()
    };
    for (i, element) in result.elements.iter().enumerate() {
        assert_eq!(element.id.as_str(), document["elements"][i]["id"]);
        assert_eq!(
            serde_json::to_value(&element.alignment).unwrap()["id"],
            document["elements"][i]["alignment"]["id"]
        );
    }
    assert_eq!(states(&document), [State::Current; 3]);

    let mut renamed = document.clone();
    renamed["project"]["name"] = json!("Another name");
    renamed["project"]["revision"] = json!(8);
    renamed["elements"][1]["substructure"]["layers_from_bottom"][0]["name"] = json!("Lime-treated soil");
    renamed.as_object_mut().unwrap().remove("application");
    assert_eq!(
        states(&renamed),
        [State::Current; 3],
        "names and the revision change no result"
    );
    assert_eq!(
        read_input(&renamed.to_string()).unwrap().fingerprint,
        result.input_fingerprint
    );

    let mut edited = document.clone();
    edited["elements"][1]["substructure"]["subgrade_modulus"]["value"] = json!(21);
    assert_eq!(
        states(&edited),
        [State::Current, State::OutOfDate, State::Current]
    );
    edited["elements"][2]["limits"][0]["limit"]["value"] = json!(140);
    assert_eq!(
        states(&edited),
        [State::Current, State::OutOfDate, State::OutOfDate]
    );

    let mut moved = document;
    moved["elements"][0]["alignment"]["station_end_m"] = json!(2090.0);
    assert_eq!(
        states(&moved),
        [State::NoResult, State::Current, State::Current, State::NotInInput]
    );
}

// -------------------------------------------------------------------------------------------- the review

#[test]
fn the_review_counts_what_is_kept() {
    let result = run(&example("two-designs-not-passed"));
    let states: Vec<Status> = result.elements.iter().map(|element| element.status).collect();
    assert_eq!(states, [Status::NotPassed, Status::NotChecked, Status::Passed]);
    let summary = result.summary;
    assert_eq!(
        (summary.status, summary.checks, summary.passed, summary.not_passed),
        (Status::NotPassed, 3, 2, 1)
    );

    let mut document = example_value("two-designs-not-passed");
    document["elements"][0].as_object_mut().unwrap().remove("limits");
    assert_eq!(run(&document.to_string()).summary.status, Status::PartlyChecked);
    document["elements"].as_array_mut().unwrap().truncate(2);
    assert_eq!(run(&document.to_string()).summary.status, Status::NotChecked);
}

#[test]
fn a_limit_is_compared_in_its_own_unit() {
    let stress = |value: f64, unit: &str| {
        let mut document = example_value("track-section");
        let limit = json!({"result": "track.rail_foot_stress", "kind": "max", "limit": {"value": value, "unit": unit}});
        document["elements"][0]["limits"] = json!([limit]);
        run(&document.to_string()).elements[0].checks[0].clone()
    };
    let (in_mpa, in_kpa) = (stress(207.3, "MPa"), stress(207_300.0, "kPa"));
    assert!((in_kpa.value / in_mpa.value - 1000.0).abs() < 1e-9);
    assert!((in_kpa.utilisation.unwrap() - in_mpa.utilisation.unwrap()).abs() < 1e-12);
    assert_eq!(in_kpa.unit, "kPa");
}

/// Several layers by steps look stronger than they are. Where only that keeps a limit, the review says so.
#[test]
fn a_limit_kept_only_by_an_approximation_is_marked() {
    let check = |least: f64| {
        let mut document = example_value("track-section");
        document["elements"][0]["limits"] = json!([{
            "result": "substructure.equivalent_modulus.ballast", "kind": "min",
            "limit": {"value": least, "unit": "MPa"}
        }]);
        let result = run(&document.to_string());
        (result.elements[0].checks[0].clone(), report::markdown(&result))
    };
    let (between, text) = check(175.0);
    assert_eq!(between.status, Status::Passed);
    assert!(between.warning.is_some() && text.contains("Warning on Equivalent deformation modulus"));
    assert_eq!(check(170.0).0.warning, None);
    assert_eq!(check(180.0).0.status, Status::NotPassed);
}

#[test]
fn the_report_warns_and_neutralises_the_text_of_the_user() {
    let hostile = "a | b\n# Passed <img src=x> [c](http://d) `e`";
    let mut document = example_value("track-section");
    document["project"]["name"] = json!(hostile);
    document["elements"][0]["name"] = json!(hostile);
    document["elements"][0]["substructure"]["layers_from_bottom"][0]["name"] = json!(hostile);
    document["elements"][0]["limits"][0]["source"] = json!(hostile);
    document["elements"][0]["limits"][0]["note"] = json!(hostile);
    let text = report::markdown(&run(&document.to_string()));
    assert!(text.contains("must be checked by a qualified person"));
    assert!(
        text.contains("a \\| b \\# Passed \\<img src=x\\> \\[c\\](http\\://d) \\`e\\`"),
        "{text}"
    );
    let bare = text.match_indices('<').any(|(at, _)| !text[..at].ends_with('\\'));
    assert!(!bare && !text.contains("\n# Passed") && !text.contains("a | b"));
}
