//! The input document.

use core::fmt;
use std::collections::HashSet;

use coypu_designer_core::units::{
    Angle, Area, BeddingModulus, Force, Length, LineForce, Pressure, SecondMoment, SectionModulus, Speed,
    Stiffness, Temperature, ThermalExpansion, TrackModulus,
};
use coypu_designer_sheet::language::Language;
use serde::de::{Deserializer, Error as _};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::measure::{Measure, RawMeasure};
use crate::surfaces::{surfaces, LayerKind, Surface, UnderLayers};
use crate::{fingerprint, FORMAT_VERSION, INPUT_FORMAT};

/// Greatest number of elements in a document.
pub(crate) const MAX_ELEMENTS: usize = 10_000;
/// Greatest number of limits of an element.
pub(crate) const MAX_LIMITS: usize = 200;
/// Greatest length of a name or a source, as in Builder's definitions.
pub(crate) const MAX_NAME: usize = 200;
/// Greatest number of source files.
const MAX_SOURCES: usize = 200;
/// Greatest length of a note.
const MAX_NOTE: usize = 500;
/// Greatest station, in metres.
const MAX_STATION: f64 = 1e7;

/// One reason why a document is refused, with the path of the field.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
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
#[serde(from = "FlatElement")]
pub struct Element {
    /// Builder's permanent id.
    pub id: EntityId,
    /// A name, for the reader only.
    pub name: Option<String>,
    /// Where the element lies.
    pub alignment: Alignment,
    /// What is calculated, and the limits.
    pub work: Work,
}

/// The calculations of one part of the design with the user's limits.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Work {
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

/// An element as the document writes it: everything beside each other.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FlatElement {
    id: EntityId,
    #[serde(default)]
    name: Option<String>,
    alignment: Alignment,
    #[serde(default)]
    substructure: Option<SubstructureInput>,
    #[serde(default)]
    track: Option<TrackInput>,
    #[serde(default)]
    welded_rail: Option<WeldedRailInput>,
    #[serde(default)]
    limits: Vec<Limit>,
}

impl From<FlatElement> for Element {
    fn from(flat: FlatElement) -> Self {
        Self {
            id: flat.id,
            name: flat.name,
            alignment: flat.alignment,
            work: Work {
                substructure: flat.substructure,
                track: flat.track,
                welded_rail: flat.welded_rail,
                limits: flat.limits,
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SubstructureInput {
    pub method: SubstructureMethod,
    pub plate_diameter: Measure<Length>,
    pub subgrade_modulus: Measure<Pressure>,
    #[serde(default)]
    pub under_layers: Option<UnderLayers>,
    pub layers_from_bottom: Vec<LayerInput>,
}

impl SubstructureInput {
    /// The surfaces from the one under the lowest layer to the top of the last.
    pub(crate) fn surfaces(&self) -> Vec<Option<Surface>> {
        let kinds: Vec<_> = self.layers_from_bottom.iter().map(|layer| layer.kind).collect();
        surfaces(&kinds, self.under_layers)
    }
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
    #[serde(default)]
    pub kind: Option<LayerKind>,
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
    let (value, document) = read::<InputDocument>(text, INPUT_FORMAT, Language::English)?;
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

/// The `format` that a text names, so that a reader can tell the documents apart.
#[must_use]
pub fn format_of(text: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct Named {
        format: String,
    }
    let named = serde_json::from_str::<Named>(text.trim_start_matches('\u{feff}'));
    named.ok().map(|named| named.format)
}

/// Parses a document of the given format: first its kind and version, then all of it.
pub(crate) fn read<T: serde::de::DeserializeOwned>(
    text: &str,
    format: &str,
    language: Language,
) -> Result<(Value, T), Vec<Refusal>> {
    // A byte order mark is legal in a file from Windows tools and means nothing.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let one = |path: &str, message: String| Vec::from([Refusal::new(path, message)]);
    let value: Value = serde_json::from_str(text)
        .map_err(|e| one("", language.fill("this is not valid JSON: {}", &[&e.to_string()])))?;
    match value.get("format").and_then(Value::as_str) {
        Some(found) if found == format => {}
        Some(found) => {
            return Err(one(
                "format",
                language.fill("\"{}\" given where \"{}\" is expected", &[found, format]),
            ))
        }
        None => {
            return Err(one(
                "format",
                language.fill("missing; a document of this kind has \"{}\" here", &[format]),
            ))
        }
    }
    match value.get("version").map(|version| (version, version.as_u64())) {
        Some((_, Some(FORMAT_VERSION))) => {}
        Some((found, _)) => {
            let versions = [&*FORMAT_VERSION.to_string(), &*found.to_string()];
            let message = language.fill("this program reads version {}, the document has {}", &versions);
            return Err(one("version", message));
        }
        None => return Err(one("version", language.text("missing").to_owned())),
    }
    if let Some(path) = null_in(&value, String::new()) {
        return Err(one(
            &path,
            language
                .text("null is not accepted; leave the field out")
                .to_owned(),
        ));
    }
    // Parsed from the text again, because a `Value` has already lost duplicate fields.
    let document = strictly(&mut serde_json::Deserializer::from_str(text))?;
    Ok((value, document))
}

/// Parses and names the field where it fails.
pub(crate) fn strictly<'de, T, D>(deserializer: D) -> Result<T, Vec<Refusal>>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
    D::Error: fmt::Display,
{
    serde_path_to_error::deserialize(deserializer).map_err(|error| {
        let path = error.path().to_string();
        let path = if path == "." { "" } else { path.as_str() };
        Vec::from([Refusal::new(path, error.inner().to_string())])
    })
}

pub(crate) fn null_in(value: &Value, path: String) -> Option<String> {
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
    let english = Language::English;
    let mut refusals = Vec::new();
    let project = document.project.name.as_deref();
    check_text("project.name", project, MAX_NAME, english, &mut refusals);
    check_sources(&document.sources, english, &mut refusals);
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
        check_alignment(
            &element.alignment,
            &format!("{path}.alignment"),
            english,
            &mut refusals,
        );
        if !places.insert(place_of(&element.id, &element.alignment)) {
            let message = "an earlier element has the same id and the same station range";
            refusals.push(Refusal::new(path.clone(), message));
        }
        check_text(
            &format!("{path}.name"),
            element.name.as_deref(),
            MAX_NAME,
            english,
            &mut refusals,
        );
        check_work(&element.work, &path, english, &mut refusals);
    }
    refusals
}

/// What tells two elements apart: the same id may stand on another range.
pub(crate) fn place_of(id: &EntityId, alignment: &Alignment) -> (EntityId, EntityId, u64, u64) {
    // Zero has two signs in f64 and one meaning.
    let station = |metres: f64| (metres + 0.0).to_bits();
    (
        id.clone(),
        alignment.id.clone(),
        station(alignment.station_start_m),
        station(alignment.station_end_m),
    )
}

pub(crate) fn check_alignment(
    alignment: &Alignment,
    path: &str,
    language: Language,
    refusals: &mut Vec<Refusal>,
) {
    let (start, end) = (alignment.station_start_m, alignment.station_end_m);
    if !(start.abs() <= MAX_STATION && end.abs() <= MAX_STATION && start < end) {
        let text =
            "the stations {} m to {} m are refused: the first must be below the last, and both within ±{} m";
        let numbers = [start, end, MAX_STATION].map(|metres| language.number(&metres.to_string()));
        refusals.push(Refusal::new(
            path,
            language.fill(text, &numbers.each_ref().map(String::as_str)),
        ));
    }
}

pub(crate) fn check_sources(sources: &[Source], language: Language, refusals: &mut Vec<Refusal>) {
    if sources.len() > MAX_SOURCES {
        let numbers = [&*sources.len().to_string(), &*MAX_SOURCES.to_string()];
        let message = language.fill("{} files given; up to {} are accepted", &numbers);
        refusals.push(Refusal::new("sources", message));
    }
    for (i, Source { name, sha256 }) in sources.iter().enumerate() {
        let path = format!("sources[{i}].name");
        // A folder can hold the name of a person, and a result travels further than the file.
        if name.is_empty() || name.contains(|c: char| matches!(c, '/' | '\\' | ':') || c.is_control()) {
            let text = "the name of a file without its folder is expected";
            refusals.push(Refusal::new(&*path, language.text(text)));
        }
        check_text(&path, Some(name), MAX_NAME, language, refusals);
        if !is_hexadecimal(sha256, 64) {
            let text = "a SHA-256 is 64 lowercase hexadecimal characters";
            refusals.push(Refusal::new(format!("sources[{i}].sha256"), language.text(text)));
        }
    }
}

/// The path of a member of an object, which has no path itself where it is the whole document.
pub(crate) fn member(path: &str, name: &str) -> String {
    if path.is_empty() {
        name.to_owned()
    } else {
        format!("{path}.{name}")
    }
}

pub(crate) fn check_work(work: &Work, path: &str, language: Language, refusals: &mut Vec<Refusal>) {
    let mut refuse = |path: String, text| refusals.push(Refusal::new(path, language.text(text)));
    if work.substructure.is_none() && work.track.is_none() && work.welded_rail.is_none() {
        refuse(
            path.to_owned(),
            "nothing to calculate: give substructure, track or welded_rail",
        );
    }
    let layers = work
        .substructure
        .iter()
        .flat_map(|input| &input.layers_from_bottom);
    let layer_path = |i: usize| member(path, &format!("substructure.layers_from_bottom[{i}]"));
    let mut keys = HashSet::new();
    for (i, layer) in layers.clone().enumerate() {
        if !is_key(&layer.key) {
            let text = "a key begins with a letter and has at most 40 of a-z, 0-9 and _";
            refuse(format!("{}.key", layer_path(i)), text);
        } else if !keys.insert(layer.key.as_str()) {
            refuse(
                format!("{}.key", layer_path(i)),
                "an earlier layer has the same key",
            );
        }
    }
    let limit_path = |i: usize| member(path, &format!("limits[{i}]"));
    let mut limits = HashSet::new();
    for (i, limit) in work.limits.iter().enumerate() {
        if !limits.insert((limit.result.as_str(), limit.kind)) {
            refuse(limit_path(i), "an earlier limit has the same result and kind");
        }
    }
    for (i, layer) in layers.enumerate() {
        let path = format!("{}.name", layer_path(i));
        check_text(&path, layer.name.as_deref(), MAX_NAME, language, refusals);
    }
    if work.limits.len() > MAX_LIMITS {
        let numbers = [&*work.limits.len().to_string(), &*MAX_LIMITS.to_string()];
        let message = language.fill("{} limits given; up to {} are accepted", &numbers);
        refusals.push(Refusal::new(member(path, "limits"), message));
    }
    for (i, limit) in work.limits.iter().enumerate() {
        let path = limit_path(i);
        let (source, note) = (limit.source.as_deref(), limit.note.as_deref());
        check_text(&format!("{path}.source"), source, MAX_NAME, language, refusals);
        check_text(&format!("{path}.note"), note, MAX_NOTE, language, refusals);
    }
}

pub(crate) fn check_text(
    path: &str,
    text: Option<&str>,
    longest: usize,
    language: Language,
    refusals: &mut Vec<Refusal>,
) {
    let length = text.map_or(0, |text| text.chars().count());
    if length > longest {
        let numbers = [&*length.to_string(), &*longest.to_string()];
        let message = language.fill("{} characters; up to {} are accepted", &numbers);
        refusals.push(Refusal::new(path, message));
    }
}

pub(crate) fn is_hexadecimal(text: &str, length: usize) -> bool {
    text.len() == length && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn is_key(key: &str) -> bool {
    key.len() <= 40
        && key.starts_with(|c: char| c.is_ascii_lowercase())
        && key.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_'))
}
