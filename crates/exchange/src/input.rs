//! The input document.

use core::fmt;
use std::collections::HashSet;

use coypu_designer_core::units::{
    Angle, Area, BeddingModulus, Force, Length, LineForce, Pressure, SecondMoment, SectionModulus, Speed,
    Stiffness, Temperature, ThermalExpansion, TrackModulus,
};
use serde::de::{Deserializer, Error as _};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::measure::{Measure, RawMeasure};
use crate::{fingerprint, FORMAT_VERSION, INPUT_FORMAT};

/// Greatest number of elements in a document.
const MAX_ELEMENTS: usize = 10_000;
/// Greatest number of limits of an element.
const MAX_LIMITS: usize = 200;
/// Greatest length of a name or a source, as in Builder's definitions.
const MAX_NAME: usize = 200;
/// Greatest number of source files.
const MAX_SOURCES: usize = 200;
/// Greatest length of a note.
const MAX_NOTE: usize = 500;
/// Greatest station, in metres.
const MAX_STATION: f64 = 1e7;

/// One reason why a document is refused, with the path of the field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// For example `elements[0].substructure.subgrade_modulus`; empty for the document as a whole.
    pub path: String,
    /// What is wrong.
    pub message: String,
}

impl Refusal {
    pub(crate) fn new(path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            message: message.into(),
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.path.is_empty() {
            f.write_str(&self.message)
        } else {
            write!(f, "{}: {}", self.path, self.message)
        }
    }
}

impl std::error::Error for Refusal {}

/// Builder's permanent id of an entity: a UUID as 32 lowercase hexadecimal characters.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct EntityId(String);

impl EntityId {
    /// The id as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for EntityId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        if is_hexadecimal(&text, 32) {
            Ok(Self(text))
        } else {
            Err(D::Error::custom(
                "an id is 32 lowercase hexadecimal characters; write a UUID without its dashes",
            ))
        }
    }
}

/// The program that wrote a document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Application {
    /// Its name.
    pub name: String,
    /// Its version.
    pub version: String,
}

/// A file that a document was made from, so that another program can tell when a newer one exists.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// The file's name, without a folder.
    pub name: String,
    /// SHA-256 of its bytes, as 64 lowercase hexadecimal characters.
    pub sha256: String,
}

/// The project in Builder.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    /// The project's id.
    pub id: EntityId,
    /// Its name, for the reader only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Its revision, as Builder counts them.
    pub revision: u64,
}

/// Where an element lies.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Alignment {
    /// The alignment's id.
    pub id: EntityId,
    /// First station in metres.
    pub station_start_m: f64,
    /// Last station in metres, above the first.
    pub station_end_m: f64,
}

/// One element of the design with what is to be calculated for it.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Element {
    /// Builder's permanent id.
    pub id: EntityId,
    /// A name, for the reader only.
    #[serde(default)]
    pub name: Option<String>,
    /// Where the element lies.
    pub alignment: Alignment,
    /// The layers under the track.
    #[serde(default)]
    pub(crate) substructure: Option<SubstructureInput>,
    /// The rail, the sleepers and the ballast.
    #[serde(default)]
    pub(crate) track: Option<TrackInput>,
    /// The continuous welded rail.
    #[serde(default)]
    pub(crate) welded_rail: Option<WeldedRailInput>,
    /// The user's limits.
    #[serde(default)]
    pub limits: Vec<Limit>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SubstructureInput {
    pub method: SubstructureMethod,
    pub plate_diameter: Measure<Length>,
    pub subgrade_modulus: Measure<Pressure>,
    pub layers_from_bottom: Vec<LayerInput>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum SubstructureMethod {
    Odemark {
        correction_factor: f64,
        poisson_ratio: f64,
    },
    Ivanov {},
    LayeredElastic {
        poisson_ratio: f64,
    },
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LayerInput {
    pub key: String,
    #[serde(default)]
    pub name: Option<String>,
    pub thickness: Measure<Length>,
    pub modulus: Measure<Pressure>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TrackInput {
    pub rail: BendingRail,
    pub foundation: FoundationInput,
    pub sleeper_spacing: Measure<Length>,
    pub contact_width: Measure<Length>,
    pub contact_length: Measure<Length>,
    pub rail_distance: Measure<Length>,
    pub ballast_thickness: Measure<Length>,
    pub under_ballast: UnderBallastInput,
    pub wheels: Vec<WheelInput>,
    pub dynamic: DynamicInput,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BendingRail {
    pub elasticity: Measure<Pressure>,
    pub second_moment: Measure<SecondMoment>,
    pub section_modulus_foot: Measure<SectionModulus>,
    #[serde(default)]
    pub section_modulus_head: Option<Measure<SectionModulus>>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum FoundationInput {
    TrackModulus { modulus: Measure<TrackModulus> },
    SupportStiffness { stiffness: Measure<Stiffness> },
    BeddingModulus { modulus: Measure<BeddingModulus> },
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum UnderBallastInput {
    LoadSpread { angle: Measure<Angle> },
    Boussinesq {},
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WheelInput {
    pub position: Measure<Length>,
    pub load: Measure<Force>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum DynamicInput {
    Eisenmann {
        speed: Measure<Speed>,
        track_condition: f64,
        certainty_rail: f64,
        certainty_ballast: f64,
        certainty_formation: f64,
    },
    Given {
        rail: f64,
        ballast: f64,
        formation: f64,
    },
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WeldedRailInput {
    pub rail: AxialRail,
    pub neutral: NeutralInput,
    pub lowest_temperature: Measure<Temperature>,
    pub highest_temperature: Measure<Temperature>,
    pub resistance: ResistanceInput,
    pub rail_length: Measure<Length>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AxialRail {
    pub elasticity: Measure<Pressure>,
    pub area: Measure<Area>,
    pub expansion: Measure<ThermalExpansion>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum NeutralInput {
    Given {
        temperature: Measure<Temperature>,
    },
    Tensioning {
        rail_temperature: Measure<Temperature>,
        freed_length: Measure<Length>,
        extension: Measure<Length>,
    },
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum ResistanceInput {
    Constant {
        resistance: Measure<LineForce>,
    },
    ElasticPlastic {
        resistance: Measure<LineForce>,
        elastic_displacement: Measure<Length>,
    },
}

/// Which side of a limit is allowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LimitKind {
    /// The result may not be above the limit.
    Max,
    /// The result may not be below the limit.
    Min,
}

/// A limit that the user sets for a result.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limit {
    /// The key of the result, for example `track.rail_foot_stress`.
    pub result: String,
    /// The allowed side.
    pub kind: LimitKind,
    /// The value.
    pub(crate) limit: RawMeasure,
    /// Where the limit comes from: a short reference, never a quotation.
    #[serde(default)]
    pub source: Option<String>,
    /// A remark.
    #[serde(default)]
    pub note: Option<String>,
}

/// A whole input document.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputDocument {
    /// Always [`INPUT_FORMAT`].
    pub format: String,
    /// Always [`FORMAT_VERSION`].
    pub version: u64,
    /// The program that wrote the document.
    #[serde(default)]
    pub application: Option<Application>,
    /// The files it was made from.
    #[serde(default)]
    pub sources: Vec<Source>,
    /// The project.
    pub project: Project,
    /// The elements.
    pub elements: Vec<Element>,
}

/// A checked input document with its fingerprints.
#[derive(Clone, Debug, PartialEq)]
pub struct Input {
    /// The document.
    pub document: InputDocument,
    /// Fingerprint of the whole document.
    pub fingerprint: String,
    /// Fingerprint of each element, in the order of the document.
    pub element_fingerprints: Vec<String>,
}

/// Parses a document strictly and checks everything that needs no calculation.
///
/// # Errors
///
/// The reasons why the document is refused. Unknown fields, `null` and duplicate fields are refused, so that a
/// misspelt field never goes unnoticed.
pub fn read_input(text: &str) -> Result<Input, Vec<Refusal>> {
    let (value, document) = read::<InputDocument>(text, INPUT_FORMAT)?;
    let refusals = check(&document);
    if !refusals.is_empty() {
        return Err(refusals);
    }
    let elements = value.get("elements").and_then(Value::as_array);
    let element_fingerprints = elements.into_iter().flatten().map(fingerprint::of).collect();
    Ok(Input {
        document,
        fingerprint: fingerprint::of(&value),
        element_fingerprints,
    })
}

/// Parses a document of the given format: first its kind and version, then all of it.
pub(crate) fn read<T: serde::de::DeserializeOwned>(
    text: &str,
    format: &str,
) -> Result<(Value, T), Vec<Refusal>> {
    // A byte order mark is legal in a file from Windows tools and means nothing.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let one = |path: &str, message: String| Vec::from([Refusal::new(path, message)]);
    let value: Value =
        serde_json::from_str(text).map_err(|e| one("", format!("this is not valid JSON: {e}")))?;
    match value.get("format").and_then(Value::as_str) {
        Some(found) if found == format => {}
        Some(found) => {
            return Err(one(
                "format",
                format!("\"{found}\" given where \"{format}\" is expected"),
            ))
        }
        None => {
            return Err(one(
                "format",
                format!("missing; a document of this kind begins with \"{format}\""),
            ))
        }
    }
    match value.get("version").map(|version| (version, version.as_u64())) {
        Some((_, Some(FORMAT_VERSION))) => {}
        Some((found, _)) => {
            let message = format!("this program reads version {FORMAT_VERSION}, the document has {found}");
            return Err(one("version", message));
        }
        None => return Err(one("version", "missing".to_owned())),
    }
    if let Some(path) = null_in(&value, String::new()) {
        return Err(one(&path, "null is not accepted; leave the field out".to_owned()));
    }
    // Parsed from the text again, because a `Value` has already lost duplicate fields.
    let mut deserializer = serde_json::Deserializer::from_str(text);
    let document = serde_path_to_error::deserialize(&mut deserializer).map_err(|error| {
        let path = error.path().to_string();
        let path = if path == "." { String::new() } else { path };
        one(&path, error.into_inner().to_string())
    })?;
    Ok((value, document))
}

fn null_in(value: &Value, path: String) -> Option<String> {
    match value {
        Value::Null => Some(path),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .find_map(|(i, item)| null_in(item, format!("{path}[{i}]"))),
        Value::Object(members) => members.iter().find_map(|(key, member)| {
            null_in(
                member,
                if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                },
            )
        }),
        _ => None,
    }
}

fn check(document: &InputDocument) -> Vec<Refusal> {
    let mut refusals = Vec::new();
    check_text(
        "project.name",
        document.project.name.as_deref(),
        MAX_NAME,
        &mut refusals,
    );
    check_sources(&document.sources, &mut refusals);
    if document.elements.is_empty() || document.elements.len() > MAX_ELEMENTS {
        let message = format!(
            "{} elements given; 1 to {MAX_ELEMENTS} are accepted",
            document.elements.len()
        );
        refusals.push(Refusal::new("elements", message));
    }
    let mut places = HashSet::new();
    for (i, element) in document.elements.iter().enumerate() {
        let path = format!("elements[{i}]");
        let alignment = &element.alignment;
        let (start, end) = (alignment.station_start_m, alignment.station_end_m);
        if !(start.abs() <= MAX_STATION && end.abs() <= MAX_STATION && start < end) {
            let message = format!(
                "the stations {start} m to {end} m are refused: the first must be below the last, and both within \
                 ±{MAX_STATION} m"
            );
            refusals.push(Refusal::new(format!("{path}.alignment"), message));
        }
        // Zero has two signs in f64 and one meaning.
        let place = (
            element.id.clone(),
            alignment.id.clone(),
            (start + 0.0).to_bits(),
            (end + 0.0).to_bits(),
        );
        if !places.insert(place) {
            let message = "an earlier element has the same id and the same station range";
            refusals.push(Refusal::new(path.clone(), message));
        }
        check_element(element, &path, &mut refusals);
    }
    refusals
}

fn check_sources(sources: &[Source], refusals: &mut Vec<Refusal>) {
    if sources.len() > MAX_SOURCES {
        let message = format!("{} files given; up to {MAX_SOURCES} are accepted", sources.len());
        refusals.push(Refusal::new("sources", message));
    }
    for (i, Source { name, sha256 }) in sources.iter().enumerate() {
        // A folder can hold the name of a person, and a result travels further than the file.
        if name.is_empty() || name.contains(|c: char| matches!(c, '/' | '\\' | ':') || c.is_control()) {
            let message = "the name of a file without its folder is expected";
            refusals.push(Refusal::new(format!("sources[{i}].name"), message));
        }
        check_text(&format!("sources[{i}].name"), Some(name), MAX_NAME, refusals);
        if !is_hexadecimal(sha256, 64) {
            let message = "a SHA-256 is 64 lowercase hexadecimal characters";
            refusals.push(Refusal::new(format!("sources[{i}].sha256"), message));
        }
    }
}

fn check_element(element: &Element, path: &str, refusals: &mut Vec<Refusal>) {
    check_text(
        &format!("{path}.name"),
        element.name.as_deref(),
        MAX_NAME,
        refusals,
    );
    if element.substructure.is_none() && element.track.is_none() && element.welded_rail.is_none() {
        let message = "nothing to calculate: give substructure, track or welded_rail";
        refusals.push(Refusal::new(path, message));
    }
    if let Some(substructure) = &element.substructure {
        let mut keys = HashSet::new();
        for (i, layer) in substructure.layers_from_bottom.iter().enumerate() {
            let path = format!("{path}.substructure.layers_from_bottom[{i}]");
            if !is_key(&layer.key) {
                let message = "a key begins with a letter and has at most 40 of a-z, 0-9 and _";
                refusals.push(Refusal::new(format!("{path}.key"), message));
            } else if !keys.insert(layer.key.as_str()) {
                refusals.push(Refusal::new(
                    format!("{path}.key"),
                    "an earlier layer has the same key",
                ));
            }
            check_text(&format!("{path}.name"), layer.name.as_deref(), MAX_NAME, refusals);
        }
    }
    if element.limits.len() > MAX_LIMITS {
        let message = format!(
            "{} limits given; up to {MAX_LIMITS} are accepted",
            element.limits.len()
        );
        refusals.push(Refusal::new(format!("{path}.limits"), message));
    }
    let mut limits = HashSet::new();
    for (i, limit) in element.limits.iter().enumerate() {
        let path = format!("{path}.limits[{i}]");
        if !limits.insert((limit.result.as_str(), limit.kind)) {
            refusals.push(Refusal::new(
                path.clone(),
                "an earlier limit has the same result and kind",
            ));
        }
        check_text(
            &format!("{path}.source"),
            limit.source.as_deref(),
            MAX_NAME,
            refusals,
        );
        check_text(&format!("{path}.note"), limit.note.as_deref(), MAX_NOTE, refusals);
    }
}

fn check_text(path: &str, text: Option<&str>, longest: usize, refusals: &mut Vec<Refusal>) {
    let length = text.map_or(0, |text| text.chars().count());
    if length > longest {
        refusals.push(Refusal::new(
            path,
            format!("{length} characters; up to {longest} are accepted"),
        ));
    }
}

fn is_hexadecimal(text: &str, length: usize) -> bool {
    text.len() == length && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn is_key(key: &str) -> bool {
    key.len() <= 40
        && key.starts_with(|c: char| c.is_ascii_lowercase())
        && key.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_'))
}
