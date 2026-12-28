//! Compares a part of a document with its schema, where it may still be unfinished: a wrong or unknown field is an
//! error, a missing one is only listed. It knows the few words of JSON Schema that this project's schemas use for the
//! parts of an element.

use std::sync::LazyLock;

use coypu_designer_sheet::language::Language;
use serde_json::{Map, Value};

use crate::input::{member, Refusal};
use crate::schema;

/// What a comparison finds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Findings {
    /// What is wrong.
    pub refusals: Vec<Refusal>,
    /// The paths of the fields that a calculation still needs.
    pub missing: Vec<String>,
}

/// Compares a value with a definition of the input schema, such as `track`.
pub(crate) fn examine(value: &Value, definition: &str, path: &str, language: Language) -> Findings {
    static INPUT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(schema::INPUT).unwrap_or_default());
    let mut findings = Findings::default();
    let definitions = &INPUT["$defs"];
    let walk = Walk {
        definitions,
        language,
    };
    walk.compare(value, &definitions[definition], path, &mut findings);
    findings
}

struct Walk<'a> {
    definitions: &'a Value,
    language: Language,
}

impl Walk<'_> {
    fn refuse(&self, path: &str, text: &'static str, values: &[&str], findings: &mut Findings) {
        findings
            .refusals
            .push(Refusal::new(path, self.language.fill(text, values)));
    }

    fn compare(&self, value: &Value, schema: &Value, path: &str, findings: &mut Findings) {
        if let Some(name) = schema["$ref"]
            .as_str()
            .and_then(|link| link.strip_prefix("#/$defs/"))
        {
            return self.compare(value, &self.definitions[name], path, findings);
        }
        if let Some(kinds) = schema["oneOf"].as_array() {
            return self.choose(value, kinds, path, findings);
        }
        if let Some(accepted) = schema["enum"].as_array() {
            if !accepted.contains(value) {
                let accepted: Vec<&str> = accepted.iter().filter_map(Value::as_str).collect();
                let given = value.to_string();
                self.refuse(
                    path,
                    "{} is not accepted here; use {}",
                    &[&given, &accepted.join(", ")],
                    findings,
                );
            }
            return;
        }
        match schema["type"].as_str() {
            Some("object") => match value.as_object() {
                Some(members) => self.members(members, schema, path, findings),
                None => self.refuse(path, "an object is expected here", &[], findings),
            },
            Some("array") => match value.as_array() {
                Some(entries) => self.entries(entries, schema, path, findings),
                None => self.refuse(path, "a list is expected here", &[], findings),
            },
            Some("number") if !value.is_number() => {
                self.refuse(path, "a number is expected here", &[], findings);
            }
            Some("string") => match value.as_str() {
                Some(text) => {
                    let longest = schema["maxLength"].as_u64().unwrap_or(u64::MAX);
                    let length = text.chars().count() as u64;
                    if length > longest {
                        let numbers = [&*length.to_string(), &*longest.to_string()];
                        self.refuse(path, "{} characters; up to {} are accepted", &numbers, findings);
                    }
                }
                None => self.refuse(path, "a text is expected here", &[], findings),
            },
            _ => {}
        }
    }

    /// One of several kinds, told apart by the member `type`.
    fn choose(&self, value: &Value, kinds: &[Value], path: &str, findings: &mut Findings) {
        let names = || kinds.iter().map(|kind| &kind["properties"]["type"]["const"]);
        let Some(given) = value.as_object().map(|members| members.get("type")) else {
            return self.refuse(path, "an object is expected here", &[], findings);
        };
        let kind = kinds.iter().zip(names()).find(|(_, name)| given == Some(name));
        if let Some((kind, _)) = kind {
            return self.compare(value, kind, path, findings);
        }
        let known: Vec<&str> = names().filter_map(Value::as_str).collect();
        let given = given.map_or_else(|| "\"\"".to_owned(), ToString::to_string);
        let path = member(path, "type");
        self.refuse(
            &path,
            "{} is not accepted here; use {}",
            &[&given, &known.join(", ")],
            findings,
        );
    }

    fn members(&self, members: &Map<String, Value>, schema: &Value, path: &str, findings: &mut Findings) {
        for (name, value) in members {
            match schema["properties"].get(name) {
                Some(schema) if schema.get("const").is_some() => {}
                Some(schema) => self.compare(value, schema, &member(path, name), findings),
                None => {
                    let known = schema["properties"].as_object().into_iter().flat_map(Map::keys);
                    let known: Vec<&str> = known.map(String::as_str).collect();
                    let text = "this field is not known here; known are {}";
                    self.refuse(&member(path, name), text, &[&known.join(", ")], findings);
                }
            }
        }
        let required = schema["required"].as_array().into_iter().flatten();
        for name in required.filter_map(Value::as_str) {
            if !members.contains_key(name) {
                findings.missing.push(member(path, name));
            }
        }
    }

    fn entries(&self, entries: &[Value], schema: &Value, path: &str, findings: &mut Findings) {
        let most = schema["maxItems"].as_u64().unwrap_or(u64::MAX);
        let count = entries.len() as u64;
        if count > most {
            let numbers = [&*count.to_string(), &*most.to_string()];
            self.refuse(path, "{} entries; up to {} are accepted", &numbers, findings);
            return;
        }
        if count < schema["minItems"].as_u64().unwrap_or(0) {
            findings.missing.push(format!("{path}[{count}]"));
        }
        for (i, entry) in entries.iter().enumerate() {
            self.compare(entry, &schema["items"], &format!("{path}[{i}]"), findings);
        }
    }
}
