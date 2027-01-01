//! The program's own file, `.coypud`, and what an unfinished calculation gives.
#![allow(clippy::unwrap_used, clippy::panic, missing_docs)]

mod common;

use std::fs;
use std::path::PathBuf;

use common::every_kind;
use coypu_designer_exchange::{
    evaluate, evaluate_work, file_sha256, from_input, read_calculation, read_input, read_result, report,
    schema, CalculationFile, CalculationReference, Item, PartOutcome, Refusal, Source, Status,
};
use coypu_designer_sheet::language::Language;
use serde_json::{json, Value};

const ID: &str = "0f8fad5b-d9cb-469f-a165-70867728950e";

fn example(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    fs::read_to_string(path.join(format!("{name}.input.json"))).unwrap()
}

fn imported(text: &str) -> CalculationFile {
    from_input(text, ID.to_owned(), "Example".to_owned(), None).unwrap()
}

fn item(value: Value) -> Item {
    serde_json::from_value(value).unwrap()
}

fn small() -> Value {
    json!({
        "format": "coypu-designer-calculation",
        "version": 1,
        "id": ID,
        "name": "Small",
        "application": {"name": "COYPU Designer", "version": "0"},
        "items": [{"name": "Track 1", "track": {"wheels": [{"load": {"unit": "kN"}}]}, "limits": [{"kind": "max"}]}],
    })
}

fn validator(schema: &str) -> jsonschema::Validator {
    jsonschema::validator_for(&serde_json::from_str(schema).unwrap()).unwrap()
}

/// What the reader refuses, in every language: a text without a translation stops this test.
fn refusals(text: &str) -> Vec<Refusal> {
    let [first, others @ ..] =
        Language::ALL.map(|language| read_calculation(text, language).err().unwrap_or_default());
    for other in others {
        let paths = |refusals: &[Refusal]| {
            refusals
                .iter()
                .map(|refusal| refusal.path.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(paths(&first), paths(&other));
    }
    first
}

// ------------------------------------------------------------------------------------------- the file

#[test]
fn a_file_survives_writing_and_reading() {
    let schema = validator(schema::CALCULATION);
    let unfinished = read_calculation(&small().to_string(), Language::English).unwrap();
    for file in [
        CalculationFile::new(ID.to_owned(), "Empty".to_owned()),
        unfinished,
        imported(&example("track-section")),
        imported(&example("two-designs-not-passed")),
    ] {
        let text = file.write().unwrap();
        assert!(schema.is_valid(&serde_json::from_str(&text).unwrap()), "{text}");
        let again = read_calculation(&text, Language::English).unwrap();
        assert_eq!(again.id, ID, "the id is permanent");
        assert_eq!(again.items, file.items);
        assert_eq!(again.write().unwrap(), text);
    }
}

/// Builder tells from the fingerprint whether a result is current. It must not change on the way through this program.
#[test]
fn an_input_document_comes_out_with_the_same_fingerprints() {
    let mut without_limits: Value = serde_json::from_str(&example("track-section")).unwrap();
    without_limits["elements"][0]["limits"] = json!([]);
    for text in [
        example("track-section"),
        example("two-designs-not-passed"),
        without_limits.to_string(),
    ] {
        let saved = imported(&text).write().unwrap();
        let (document, left_out) = read_calculation(&saved, Language::English)
            .unwrap()
            .to_input(Language::English)
            .unwrap();
        assert_eq!(left_out, 0);
        let (before, after) = (read_input(&text).unwrap(), read_input(&document).unwrap());
        assert_eq!(before.fingerprint, after.fingerprint);
        assert_eq!(before.element_fingerprints, after.element_fingerprints);
        assert_eq!(before.document.elements, after.document.elements);
        assert_eq!(
            evaluate(&before).unwrap().elements,
            evaluate(&after).unwrap().elements
        );
    }
}

#[test]
fn a_file_names_the_document_it_was_made_from() {
    let text = example("track-section");
    let source = Source {
        name: "track-section.input.json".to_owned(),
        sha256: file_sha256(text.as_bytes()),
    };
    let file = from_input(&text, ID.to_owned(), "Example".to_owned(), Some(source.clone())).unwrap();
    assert_eq!(file.sources, std::slice::from_ref(&source));
    let (document, _) = file.to_input(Language::English).unwrap();
    assert_eq!(read_input(&document).unwrap().document.sources, [source]);
}

/// Only what belongs to an element of Builder goes back to Builder. This program makes no element ids.
#[test]
fn parts_without_an_element_stay_here() {
    let mut file = imported(&example("track-section"));
    file.items.push(item(every_kind().swap_remove(0)));
    let (document, left_out) = file.to_input(Language::English).unwrap();
    assert_eq!(left_out, 1);
    assert_eq!(
        read_input(&document).unwrap().document.elements.len(),
        file.items.len() - 1
    );
    for language in Language::ALL {
        let small = read_calculation(&small().to_string(), language).unwrap();
        assert!(small.to_input(language).is_err());
    }
}

/// The schema and the program refuse the same files.
#[test]
fn malformed_files_are_refused_by_the_schema_and_the_program() {
    let schema = validator(schema::CALCULATION);
    assert!(schema.is_valid(&small()));
    assert_eq!(refusals(&small().to_string()), []);
    let element = json!({"id": "9b2f6c1e8d7a4b3c9e0f1a2b3c4d5e6f",
        "alignment": {"id": "0a1b2c3d4e5f40718293a4b5c6d7e8f9", "station_start_m": 0, "station_end_m": 1}});
    let cases = [
        ("/format", json!("coypu-designer-input"), "format"),
        ("/version", json!(2), "version"),
        ("/id", json!(ID.to_uppercase()), "id"),
        ("/id", json!(ID.replace('-', "")), "id"),
        ("/name", json!(" "), "name"),
        ("/name", json!("a".repeat(201)), "name"),
        ("/name", json!(null), "name"),
        ("/items/0/name", json!("a".repeat(201)), "items[0].name"),
        ("/items/0/unknown", json!(1), "items[0].unknown"),
        ("/items/0/element", json!({"id": "stops"}), "items[0].element.id"),
        ("/items/0/track", json!([]), "items[0].track"),
        ("/items/0/track/wheels", json!({}), "items[0].track.wheels"),
        (
            "/items/0/track/wheels/0/lod",
            json!({}),
            "items[0].track.wheels[0].lod",
        ),
        (
            "/items/0/track/wheels/0/load/value",
            json!("1"),
            "items[0].track.wheels[0].load.value",
        ),
        (
            "/items/0/track/wheels/0/load/unit",
            json!("t"),
            "items[0].track.wheels[0].load.unit",
        ),
        ("/items/0/track/dynamic", json!({}), "items[0].track.dynamic.type"),
        (
            "/items/0/track/dynamic",
            json!({"type": "none"}),
            "items[0].track.dynamic.type",
        ),
        ("/items/0/track/dynamic", json!(1), "items[0].track.dynamic"),
        (
            "/items/0/track/wheels",
            json!(vec![json!({}); 201]),
            "items[0].track.wheels",
        ),
        ("/items/0/limits", json!(vec![json!({}); 201]), "items[0].limits"),
        (
            "/items/0/limits/0/kind",
            json!("above"),
            "items[0].limits[0].kind",
        ),
        ("/items/0/limits/0/source", json!(1), "items[0].limits[0].source"),
        (
            "/items/0/limits/0/note",
            json!("a".repeat(501)),
            "items[0].limits[0].note",
        ),
        (
            "/sources",
            json!([{"name": "a/b", "sha256": "0".repeat(64)}]),
            "sources[0].name",
        ),
        (
            "/sources",
            json!([{"name": "b", "sha256": "0"}]),
            "sources[0].sha256",
        ),
    ];
    for (pointer, value, path) in cases {
        let mut document = small();
        let (parent, name) = pointer.rsplit_once('/').unwrap();
        document.pointer_mut(parent).unwrap()[name] = value;
        assert!(!schema.is_valid(&document), "the schema accepts {pointer}");
        let found = refusals(&document.to_string());
        assert_eq!(
            found.first().map(|refusal| refusal.path.as_str()),
            Some(path),
            "{pointer}: {found:?}"
        );
    }
    // The schema cannot say these.
    let mut document = small();
    document["items"][0]["element"] = element.clone();
    assert_eq!(refusals(&document.to_string())[0].path, "items[0].element");
    document["project"] = json!({"id": "5f0c1d2e3b4a49788796a5b4c3d2e1f0", "revision": 1});
    assert_eq!(refusals(&document.to_string()), []);
    document["items"][0]["element"]["alignment"]["station_end_m"] = json!(-1);
    assert_eq!(
        refusals(&document.to_string())[0].path,
        "items[0].element.alignment"
    );
    document["items"] = json!([{"element": element.clone()}, {"element": element}]);
    assert_eq!(refusals(&document.to_string())[0].path, "items[1].element");
    for text in [
        "",
        "{",
        "[]",
        "{\"format\": 1}",
        "{\"format\": \"coypu-designer-calculation\"}",
    ] {
        assert_eq!(refusals(text).len(), 1, "{text}");
    }
}

/// The two schemas describe the same calculations; the file only allows that something is missing.
#[test]
fn the_calculations_have_one_description() {
    fn relaxed(value: &Value) -> Value {
        match value {
            Value::Object(members) => {
                let members =
                    members
                        .iter()
                        .filter(|(name, _)| *name != "minItems")
                        .filter_map(|(name, value)| {
                            let list = value.as_array().filter(|_| name == "required");
                            match list.map(|names| names.contains(&json!("type"))) {
                                Some(true) => Some((name.clone(), json!(["type"]))),
                                Some(false) => None,
                                None => Some((name.clone(), relaxed(value))),
                            }
                        });
                Value::Object(members.collect())
            }
            Value::Array(entries) => entries.iter().map(relaxed).collect(),
            other => other.clone(),
        }
    }
    let input: Value = serde_json::from_str(schema::INPUT).unwrap();
    let file: Value = serde_json::from_str(schema::CALCULATION).unwrap();
    let whole = [
        "entity_id",
        "name",
        "application",
        "sources",
        "project",
        "alignment",
    ];
    for (name, definition) in file["$defs"].as_object().unwrap() {
        let original = &input["$defs"][name];
        if whole.contains(&name.as_str()) {
            assert_eq!(definition, original, "{name}");
        } else if name != "item" {
            assert_eq!(*definition, relaxed(original), "{name}");
        }
    }
    let known = |schema: &Value| {
        schema["properties"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<Vec<_>>()
    };
    let mut element = known(&input["$defs"]["element"]);
    element.retain(|name| name != "id" && name != "alignment");
    let mut item = known(&file["$defs"]["item"]);
    item.retain(|name| name != "element");
    assert_eq!(element, item);
}

// ------------------------------------------------------------------------------- what an item gives

/// The page shows these texts. It formats no number itself.
#[test]
fn an_item_shows_its_numbers_as_the_reports_do() {
    let outcome = imported(&example("track-section")).items[0].evaluate(Language::Czech);
    let stress = &outcome.parts[1].shown[4];
    assert_eq!(stress.key, "track.rail_foot_stress");
    assert_eq!(stress.value, "106,4 MPa");
    assert_eq!(stress.place.as_deref(), Some("0,00 m"));
    let check = &outcome.checks[1];
    assert_eq!(check.check.result, stress.key);
    assert_eq!(check.shown_value, "106,4 MPa");
    assert_eq!(check.shown_limit, "220 MPa");
    assert_eq!(check.shown_share, "48,4 %");

    // A limit can be given for every result except those of which a share has no meaning.
    let keys: Vec<&str> = outcome
        .can_have_limit
        .iter()
        .map(|choice| choice.key.as_str())
        .collect();
    assert!(keys.contains(&"track.rail_foot_stress"));
    assert!(!keys.contains(&"track.track_modulus"));
    assert!(!keys.contains(&"welded_rail.neutral_temperature"));
    for choice in &outcome.can_have_limit {
        for unit in &choice.units {
            let mut item = imported(&example("track-section")).items.remove(0);
            item.limits = Some(vec![json!({
                "result": choice.key, "kind": "max", "limit": {"value": 1, "unit": unit},
            })]);
            let outcome = item.evaluate(Language::English);
            assert_eq!(outcome.refusals, [], "{}", choice.key);
            assert_eq!(outcome.checks.len(), 1);
        }
    }
}

/// The screen shows the same numbers as the result document.
#[test]
fn an_item_gives_the_results_of_its_element() {
    for name in ["track-section", "two-designs-not-passed"] {
        let text = example(name);
        let result = evaluate(&read_input(&text).unwrap()).unwrap();
        for (item, element) in imported(&text).items.iter().zip(result.elements) {
            let outcome = item.evaluate(Language::English);
            assert_eq!(outcome.status, Some(element.status));
            assert_eq!(outcome.without_limit, element.without_limit);
            let checks: Vec<_> = outcome.checks.iter().map(|check| check.check.clone()).collect();
            assert_eq!(checks, element.checks);
            let calculations: Vec<_> = outcome
                .parts
                .into_iter()
                .map(|part| part.calculation.unwrap())
                .collect();
            assert_eq!(calculations, element.calculations);
        }
    }
    for value in every_kind() {
        let item = item(value);
        let expected = evaluate_work(&item.work().unwrap(), Language::German).unwrap();
        let outcome = item.evaluate(Language::German);
        assert_eq!(outcome.status, Some(Status::NotChecked));
        assert_eq!(
            outcome.parts[0].calculation.as_ref(),
            expected.calculations.first()
        );
        assert!(outcome.parts[0].sheet.as_ref().unwrap().same);
    }
}

/// The kinds of the layers and what lies below them give the surfaces their names, and change no number.
#[test]
fn the_kinds_of_the_layers_name_the_surfaces() {
    let file = imported(&example("two-designs-not-passed"));
    let plain = file.items.iter().find(|item| {
        item.substructure
            .as_ref()
            .is_some_and(|input| input["layers_from_bottom"][1].is_object())
    });
    let plain = plain.unwrap();
    let mut value = serde_json::to_value(plain).unwrap();
    let input = &mut value["substructure"];
    input["under_layers"] = json!("active_zone");
    input["layers_from_bottom"][0]["kind"] = json!("base");
    input["layers_from_bottom"][1]["kind"] = json!("sub_ballast");
    assert!(validator(schema::CALCULATION).is_valid(&{
        let mut file = small();
        file["items"][0]["substructure"] = input.clone();
        file
    }));
    let part = |value: &Value| item(value.clone()).evaluate(Language::Czech).parts.remove(0);
    let (before, named) = (
        item(serde_json::to_value(plain).unwrap())
            .evaluate(Language::Czech)
            .parts
            .remove(0),
        part(&value),
    );
    let surfaces = |part: &PartOutcome| part.surfaces.clone().unwrap();
    assert_eq!(surfaces(&before).from_bottom, [None, None, None]);
    assert_eq!(
        surfaces(&named).from_bottom,
        [
            Some("Subpláň"),
            Some("Zemní pláň"),
            Some("Pláň tělesa železničního spodku")
        ]
    );
    let labels: Vec<&str> = named.shown.iter().map(|result| result.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Ekvivalentní modul přetvárnosti na zemní pláni",
            "Ekvivalentní modul přetvárnosti na pláni tělesa železničního spodku"
        ]
    );
    let values = |part: &PartOutcome| {
        part.shown
            .iter()
            .map(|result| result.value.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(values(&before), values(&named));
    let meanings: Vec<_> = named
        .sheet
        .unwrap()
        .steps
        .into_iter()
        .map(|step| step.meaning)
        .collect();
    assert!(meanings
        .iter()
        .any(|meaning| meaning == "Modul přetvárnosti subpláně"));

    // Every surface has its texts in every language. An unfinished calculation has the names already.
    let input = &mut value["substructure"];
    input["layers_from_bottom"][0]
        .as_object_mut()
        .unwrap()
        .remove("name");
    input["layers_from_bottom"][1]
        .as_object_mut()
        .unwrap()
        .remove("name");
    for kinds in [
        ["base", "base"],
        ["sub_ballast", "sub_ballast"],
        ["sub_ballast", "ballast"],
        ["ballast", "base"],
    ] {
        for (i, kind) in kinds.iter().enumerate() {
            value["substructure"]["layers_from_bottom"][i]["kind"] = json!(kind);
        }
        for language in Language::ALL {
            let part = item(value.clone()).evaluate(language).parts.remove(0);
            assert_eq!(surfaces(&part).in_order, kinds != ["ballast", "base"]);
            assert!(
                part.shown.iter().all(|result| !result.label.contains("layer_")),
                "{:?}",
                part.shown
            );
        }
    }
    value["substructure"]
        .as_object_mut()
        .unwrap()
        .remove("plate_diameter");
    value["substructure"]["layers_from_bottom"][1]["kind"] = json!("sub_ballast");
    value["substructure"]["layers_from_bottom"][0]["kind"] = json!("gravel");
    let unfinished = part(&value);
    assert!(unfinished.calculation.is_none());
    assert_eq!(
        unfinished.refusals[0].path,
        "substructure.layers_from_bottom[0].kind"
    );
    assert_eq!(
        surfaces(&unfinished).from_bottom[2],
        Some("Pláň tělesa železničního spodku")
    );
}

/// An unfinished calculation says what it needs. The finished ones beside it are shown, but there is no verdict.
#[test]
fn an_unfinished_item_says_what_is_missing() {
    let file = imported(&example("track-section"));
    let mut whole = serde_json::to_value(&file.items[0]).unwrap();
    whole["track"].as_object_mut().unwrap().remove("wheels");
    whole["track"]["rail"]["elasticity"]
        .as_object_mut()
        .unwrap()
        .remove("value");
    whole["welded_rail"]["rail"]["area"]["value"] = json!(1);
    whole["limits"]
        .as_array_mut()
        .unwrap()
        .push(json!({"kind": "max", "limit": {"unit": "MPa"}}));
    let last = whole["limits"].as_array().unwrap().len() - 1;
    for language in Language::ALL {
        let outcome = item(whole.clone()).evaluate(language);
        assert_eq!(outcome.status, None);
        let [substructure, track, welded_rail] = &outcome.parts[..] else {
            panic!("three parts")
        };
        assert!(substructure.calculation.is_some() && substructure.sheet.is_some());
        assert_eq!(track.missing, ["track.rail.elasticity.value", "track.wheels"]);
        assert!(track.calculation.is_none() && track.refusals.is_empty());
        assert_eq!(welded_rail.refusals[0].path, "welded_rail.rail.area");
        assert_eq!(
            outcome.missing,
            [
                format!("limits[{last}].limit.value"),
                format!("limits[{last}].result")
            ]
        );
        // The limits of the calculations that are not there wait; the others are compared.
        assert!(outcome.refusals.is_empty(), "{:?}", outcome.refusals);
        assert!(!outcome.checks.is_empty());
        assert!(outcome
            .checks
            .iter()
            .all(|check| check.check.result.starts_with("substructure.")));
    }
}

#[test]
fn a_limit_that_cannot_be_compared_is_named() {
    let limit = |result: &str, unit: &str| json!({"result": result, "kind": "max", "limit": {"value": 1, "unit": unit}});
    let mut value = every_kind().swap_remove(20);
    assert!(value.get("track").is_some());
    value["limits"] = json!([
        limit("track.rail_foot_stress", "MPa"),
        limit("track.rail_foot_stress", "kPa"),
        limit("track.nothing", "MPa"),
        limit("track.sleeper_load", "MPa"),
        limit("welded_rail.break_gap", "mm"),
        limit("track.dynamic_factor_rail", "1"),
    ]);
    for language in Language::ALL {
        let outcome = item(value.clone()).evaluate(language);
        assert_eq!(outcome.status, None);
        assert_eq!(outcome.checks.len(), 1);
        assert_eq!(outcome.checks[0].number, 0);
        let mut paths: Vec<_> = outcome
            .refusals
            .iter()
            .map(|refusal| refusal.path.as_str())
            .collect();
        paths.sort_unstable();
        assert_eq!(
            paths,
            [
                "limits[1]",
                "limits[2].result",
                "limits[3].result",
                "limits[4].result",
                "limits[5].result"
            ]
        );
    }
}

#[test]
fn an_empty_item_gives_nothing_and_no_verdict() {
    let outcome = Item::default().evaluate(Language::English);
    assert_eq!(outcome.status, None);
    assert!(outcome.parts.is_empty() && outcome.checks.is_empty());
}

// ------------------------------------------------------------------------------- the link for Builder

/// A result can name the calculation file it was made with. Without one it looks as before.
#[test]
fn a_result_names_its_calculation() {
    let validator = validator(schema::RESULT);
    let mut result = evaluate(&read_input(&example("track-section")).unwrap()).unwrap();
    assert!(serde_json::to_value(&result)
        .unwrap()
        .get("calculation")
        .is_none());
    for (file_name, sha256) in [
        (None, None),
        (
            Some("Section | 1.coypud".to_owned()),
            Some(file_sha256(b"the file")),
        ),
    ] {
        result.calculation = Some(CalculationReference {
            id: ID.to_owned(),
            name: "Example".to_owned(),
            file_name: file_name.clone(),
            file_sha256: sha256.clone(),
        });
        let value = serde_json::to_value(&result).unwrap();
        assert!(validator.is_valid(&value));
        assert_eq!(read_result(&value.to_string()).unwrap(), result);
        let report = report::markdown(&result);
        assert!(report.contains(ID));
        assert_eq!(report.contains("Section \\| 1.coypud"), file_name.is_some());
        assert!(sha256.is_none_or(|sha256| report.contains(&sha256)));
    }
}

#[test]
fn the_sha256_is_the_one_of_the_standard() {
    // FIPS 180-2, appendix B.1: the message "abc".
    assert_eq!(
        file_sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
