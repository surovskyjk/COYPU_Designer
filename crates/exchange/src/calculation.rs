//! The program's own file, `.coypud`: a calculation that a user opens, changes and saves.
//!
//! It holds what the user entered and nothing that was calculated. It may be unfinished. Its id is made when the
//! calculation is started and never changes, so that another program can link to it.

use std::collections::HashSet;

use coypu_designer_sheet::language::Language;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::input::{
    check_alignment, check_sources, check_text, member, place_of, read, read_input, strictly, Alignment,
    Application, EntityId, Project, Refusal, Source, Work, MAX_ELEMENTS, MAX_LIMITS, MAX_NAME,
};
use crate::structure::{examine, Findings};
use crate::{fingerprint, CALCULATION_FORMAT, FORMAT_VERSION, INPUT_FORMAT};

/// The three calculations of an item, by their names in the exchange format.
pub(crate) const PARTS: [&str; 3] = ["substructure", "track", "welded_rail"];

/// A calculation file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CalculationFile {
    /// Always [`CALCULATION_FORMAT`].
    pub format: String,
    /// Always [`FORMAT_VERSION`].
    pub version: u64,
    /// The permanent id: a UUID in lowercase with dashes.
    pub id: String,
    /// The name that the user gave.
    pub name: String,
    /// The program that wrote the file.
    pub application: Application,
    /// The project in Builder, where the calculation belongs to one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<Project>,
    /// The files that the calculation was made from.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<Source>,
    /// The parts of the design.
    pub items: Vec<Item>,
}

/// One part of the design. Its calculations are written as in the exchange format, but may be unfinished.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    /// Its name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The element in Builder, where there is one. It is taken from Builder and never made here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub element: Option<ElementReference>,
    /// The layers under the track.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub substructure: Option<Value>,
    /// The rail, the sleepers and the ballast.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track: Option<Value>,
    /// The continuous welded rail.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub welded_rail: Option<Value>,
    /// The user's limits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits: Option<Vec<Value>>,
}

/// An element of Builder.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ElementReference {
    /// Its permanent id.
    pub id: EntityId,
    /// Where it lies.
    pub alignment: Alignment,
}

/// The calculation file that a result was made with, for a program that links to it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CalculationReference {
    /// Its permanent id.
    pub id: String,
    /// The name of the calculation.
    pub name: String,
    /// The name of the file, without a folder; none for a calculation that was not saved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    /// SHA-256 of the file's bytes, as 64 lowercase hexadecimal characters; none for a calculation that was not saved
    /// or was changed since.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_sha256: Option<String>,
}

/// SHA-256 of a file's bytes, as the formats write it.
#[must_use]
pub fn file_sha256(bytes: &[u8]) -> String {
    fingerprint::hexadecimal(&Sha256::digest(bytes))
}

fn this_program() -> Application {
    Application {
        name: "COYPU Designer".to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
    }
}

/// Parses a calculation file. An unfinished calculation is accepted; an unknown or wrong field is not.
///
/// # Errors
///
/// Every reason why the file is refused.
pub fn read_calculation(text: &str, language: Language) -> Result<CalculationFile, Vec<Refusal>> {
    let (_, file) = read::<CalculationFile>(text, CALCULATION_FORMAT, language)?;
    let refusals = file.check(language);
    if refusals.is_empty() {
        Ok(file)
    } else {
        Err(refusals)
    }
}

/// Makes a calculation of an input document, for example one that Builder wrote. `source` names its file.
///
/// # Errors
///
/// Every reason why the document is refused.
pub fn from_input(
    text: &str,
    id: String,
    name: String,
    source: Option<Source>,
) -> Result<CalculationFile, Vec<Refusal>> {
    let input = read_input(text)?;
    let raw: Value = strictly(&mut serde_json::Deserializer::from_str(
        text.trim_start_matches('\u{feff}'),
    ))?;
    let raw = raw
        .get("elements")
        .and_then(Value::as_array)
        .into_iter()
        .flatten();
    let items = input
        .document
        .elements
        .into_iter()
        .zip(raw)
        .map(|(element, raw)| {
            let part = |name: &str| raw.get(name).cloned();
            Item {
                name: element.name,
                element: Some(ElementReference {
                    id: element.id,
                    alignment: element.alignment,
                }),
                substructure: part("substructure"),
                track: part("track"),
                welded_rail: part("welded_rail"),
                // Also an empty list, because it is a part of the element's fingerprint.
                limits: part("limits").and_then(|limits| limits.as_array().cloned()),
            }
        });
    let mut file = CalculationFile::new(id, name);
    file.items = items.collect();
    file.project = Some(input.document.project);
    file.sources = input.document.sources;
    if let Some(source) = source.filter(|source| !file.sources.contains(source)) {
        file.sources.push(source);
    }
    let refusals = file.check(Language::English);
    if refusals.is_empty() {
        Ok(file)
    } else {
        Err(refusals)
    }
}

impl CalculationFile {
    /// An empty calculation. `id` is a new UUID in lowercase with dashes.
    #[must_use]
    pub fn new(id: String, name: String) -> Self {
        Self {
            format: CALCULATION_FORMAT.to_owned(),
            version: FORMAT_VERSION,
            id,
            name,
            application: this_program(),
            project: None,
            sources: Vec::new(),
            items: Vec::new(),
        }
    }

    /// The text of the file.
    ///
    /// # Errors
    ///
    /// None is known; a number that JSON cannot write would be one, and no such number can be read.
    pub fn write(&self) -> Result<String, Refusal> {
        let file = Self {
            application: this_program(),
            ..self.clone()
        };
        serde_json::to_string_pretty(&file)
            .map(|text| text + "\n")
            .map_err(|error| Refusal::new("", error.to_string()))
    }

    /// The parts that belong to elements of Builder as an input document, and the number of the others, which have no
    /// place there.
    ///
    /// # Errors
    ///
    /// Without a project or without such a part there is no document.
    pub fn to_input(&self, language: Language) -> Result<(String, usize), Refusal> {
        let elements: Vec<Value> = self.items.iter().filter_map(Item::to_element).collect();
        let left_out = self.items.len() - elements.len();
        let (Some(project), false) = (&self.project, elements.is_empty()) else {
            let text = "no part of this calculation belongs to an element of COYPU Builder; read an input document of \
                        Builder first";
            return Err(Refusal::new("", language.text(text)));
        };
        let mut document = json!({
            "format": INPUT_FORMAT,
            "version": FORMAT_VERSION,
            "application": this_program(),
            "project": project,
            "elements": elements,
        });
        if !self.sources.is_empty() {
            document["sources"] = json!(self.sources);
        }
        serde_json::to_string_pretty(&document)
            .map(|text| (text + "\n", left_out))
            .map_err(|error| Refusal::new("", error.to_string()))
    }

    fn check(&self, language: Language) -> Vec<Refusal> {
        let mut refusals = Vec::new();
        if !is_uuid(&self.id) {
            let text = "an id is a UUID in lowercase with its dashes";
            refusals.push(Refusal::new("id", language.text(text)));
        }
        if self.name.trim().is_empty() {
            refusals.push(Refusal::new("name", language.text("a name is needed")));
        }
        check_text("name", Some(&self.name), MAX_NAME, language, &mut refusals);
        let project = self.project.as_ref().and_then(|project| project.name.as_deref());
        check_text("project.name", project, MAX_NAME, language, &mut refusals);
        check_sources(&self.sources, language, &mut refusals);
        if self.items.len() > MAX_ELEMENTS {
            let numbers = [&*self.items.len().to_string(), &*MAX_ELEMENTS.to_string()];
            let message = language.fill("{} entries; up to {} are accepted", &numbers);
            refusals.push(Refusal::new("items", message));
        }
        let mut places = HashSet::new();
        for (i, item) in self.items.iter().enumerate() {
            let path = format!("items[{i}]");
            check_text(
                &member(&path, "name"),
                item.name.as_deref(),
                MAX_NAME,
                language,
                &mut refusals,
            );
            if let Some(element) = &item.element {
                let path = member(&path, "element");
                if self.project.is_none() {
                    let text = "an element of Builder needs the project that it belongs to";
                    refusals.push(Refusal::new(&*path, language.text(text)));
                }
                check_alignment(
                    &element.alignment,
                    &member(&path, "alignment"),
                    language,
                    &mut refusals,
                );
                if !places.insert(place_of(&element.id, &element.alignment)) {
                    let text = "an earlier element has the same id and the same station range";
                    refusals.push(Refusal::new(&*path, language.text(text)));
                }
            }
            refusals.extend(
                item.examine(&path, language)
                    .into_iter()
                    .flat_map(|(_, found)| found.refusals),
            );
        }
        refusals
    }
}

impl Item {
    /// The value of a calculation by its name.
    #[must_use]
    pub fn part(&self, name: &str) -> Option<&Value> {
        match name {
            "substructure" => self.substructure.as_ref(),
            "track" => self.track.as_ref(),
            "welded_rail" => self.welded_rail.as_ref(),
            _ => None,
        }
    }

    /// Compares every calculation that is there, and every limit, with the schema.
    pub(crate) fn examine(&self, path: &str, language: Language) -> Vec<(&'static str, Findings)> {
        let parts = PARTS.iter().filter_map(|&name| Some((name, self.part(name)?)));
        let mut all: Vec<_> = parts
            .map(|(name, value)| (name, examine(value, name, &member(path, name), language)))
            .collect();
        let limits = self.limits.as_deref().unwrap_or_default();
        let path = member(path, "limits");
        if limits.len() > MAX_LIMITS {
            let numbers = [&*limits.len().to_string(), &*MAX_LIMITS.to_string()];
            let message = language.fill("{} entries; up to {} are accepted", &numbers);
            let refusals = Vec::from([Refusal::new(path, message)]);
            all.push((
                "limits",
                Findings {
                    refusals,
                    missing: Vec::new(),
                },
            ));
            return all;
        }
        all.extend(limits.iter().enumerate().map(|(i, limit)| {
            (
                "limits",
                examine(limit, "limit", &format!("{path}[{i}]"), language),
            )
        }));
        all
    }

    /// The calculations as the exchange format writes them. Refused while something is missing.
    ///
    /// # Errors
    ///
    /// The first field that is missing or wrong.
    pub fn work(&self) -> Result<Work, Vec<Refusal>> {
        strictly(Value::Object(self.members()))
    }

    fn members(&self) -> Map<String, Value> {
        let parts = PARTS
            .iter()
            .filter_map(|&name| Some((name.to_owned(), self.part(name)?.clone())));
        let mut members: Map<String, Value> = parts.collect();
        if let Some(limits) = &self.limits {
            members.insert("limits".to_owned(), Value::Array(limits.clone()));
        }
        members
    }

    fn to_element(&self) -> Option<Value> {
        let element = self.element.as_ref()?;
        let mut members = self.members();
        members.insert("id".to_owned(), json!(element.id));
        members.insert("alignment".to_owned(), json!(element.alignment));
        if let Some(name) = &self.name {
            members.insert("name".to_owned(), json!(name));
        }
        Some(Value::Object(members))
    }
}

fn is_uuid(text: &str) -> bool {
    let groups = text.split('-').map(str::len);
    groups.eq([8, 4, 4, 4, 12])
        && text
            .bytes()
            .all(|b| matches!(b, b'-' | b'0'..=b'9' | b'a'..=b'f'))
}
