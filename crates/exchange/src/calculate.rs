//! From an input document to a result document.

use coypu_designer_core::dynamic::Dynamic;
use coypu_designer_core::error::{InputError, Problem};
use coypu_designer_core::method::Method;
use coypu_designer_core::review;
use coypu_designer_core::units::{Length, Quantity, Temperature, TrackModulus as CoreTrackModulus};
use coypu_designer_core::{substructure, track, under_ballast, welded_rail};
use coypu_designer_sheet::language::Language;
use coypu_designer_sheet::methods;

use crate::input::{
    member, Application, DynamicInput, Element, FoundationInput, Input, Limit, LimitKind, NeutralInput,
    Refusal, ResistanceInput, SubstructureInput, SubstructureMethod, TrackInput, UnderBallastInput,
    WeldedRailInput, Work,
};
use crate::measure::{Dimension, Measurable, PURE_NUMBER};
use crate::result::{
    Calculation, Check, ElementResult, MethodUsed, Position, ResultDocument, ResultItem, Status, Summary,
    ValueWithUnit,
};
use crate::{FORMAT_VERSION, NOTICE, RESULT_FORMAT};

/// One result before it is written, with what a comparison needs.
pub(crate) struct Found {
    item: ResultItem,
    dimension: Dimension,
    si: f64,
    /// Whether a limit makes sense: not for a temperature, whose zero is a convention.
    can_have_limit: bool,
    /// The same result by the exact method, where the one used is an approximation.
    exact_si: Option<f64>,
}

impl Found {
    fn of<Q: Measurable>(key: impl Into<String>, label: impl Into<String>, quantity: Q, unit: &str) -> Self {
        Self::new(key.into(), label.into(), Q::DIMENSION, quantity.si(), unit)
    }

    fn number(key: &str, label: &str, number: f64) -> Self {
        Self::new(key.to_owned(), label.to_owned(), PURE_NUMBER, number, "1")
    }

    fn new(key: String, label: String, dimension: Dimension, si: f64, unit: &str) -> Self {
        // The units are constants of this file, and a test writes every one of them.
        let value = dimension.express(si, unit).unwrap_or(f64::NAN);
        let value = ValueWithUnit {
            value,
            unit: unit.to_owned(),
        };
        let item = ResultItem {
            key,
            label,
            value,
            position: None,
        };
        Self {
            item,
            dimension,
            si,
            can_have_limit: true,
            exact_si: None,
        }
    }

    fn at(mut self, position: Length) -> Self {
        self.item.position = Some(Position {
            along_rail_m: position.si(),
        });
        self
    }

    fn without_limit(mut self) -> Self {
        self.can_have_limit = false;
        self
    }

    fn exact(mut self, exact: Option<f64>) -> Self {
        self.exact_si = exact;
        self
    }
}

/// A calculation before it is written.
pub(crate) struct Calculated {
    kind: &'static str,
    methods: Vec<&'static Method>,
    found: Vec<Found>,
    notes: Vec<String>,
}

/// Calculates every element and compares the results with the limits.
///
/// # Errors
///
/// Every reason why an element is refused. There are no partial results: a document with one refused element gives
/// none, so that nobody takes a part for the whole.
pub fn evaluate(input: &Input) -> Result<ResultDocument, Vec<Refusal>> {
    evaluate_in(input, Language::English)
}

/// The same with labels and notes in a language, for the screen. A result file is always English.
///
/// # Errors
///
/// As [`evaluate`].
pub fn evaluate_in(input: &Input, language: Language) -> Result<ResultDocument, Vec<Refusal>> {
    let document = &input.document;
    let mut refusals = Vec::new();
    let mut elements = Vec::with_capacity(document.elements.len());
    for (i, (element, fingerprint)) in document
        .elements
        .iter()
        .zip(&input.element_fingerprints)
        .enumerate()
    {
        match evaluate_element(element, fingerprint, &format!("elements[{i}]"), language) {
            Ok(result) => elements.push(result),
            Err(mut reasons) => refusals.append(&mut reasons),
        }
    }
    if !refusals.is_empty() {
        return Err(refusals);
    }
    Ok(ResultDocument {
        format: RESULT_FORMAT.to_owned(),
        version: FORMAT_VERSION,
        application: Application {
            name: "COYPU Designer".to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
        },
        sources: document.sources.clone(),
        calculation: None,
        notice: NOTICE.to_owned(),
        project: document.project.clone(),
        input_fingerprint: input.fingerprint.clone(),
        summary: summarise(&elements),
        elements,
    })
}

fn summarise(elements: &[ElementResult]) -> Summary {
    let checks = || elements.iter().flat_map(|element| &element.checks);
    let passed = checks().filter(|check| check.status == Status::Passed).count();
    let not_passed = checks().count() - passed;
    let unchecked = elements
        .iter()
        .filter(|element| element.status == Status::NotChecked)
        .count();
    let status = if not_passed > 0 {
        Status::NotPassed
    } else if unchecked == elements.len() {
        Status::NotChecked
    } else if unchecked > 0 {
        Status::PartlyChecked
    } else {
        Status::Passed
    };
    Summary {
        status,
        elements: elements.len(),
        checks: passed + not_passed,
        passed,
        not_passed,
    }
}

/// A refusal of the core with its place in the document.
pub(crate) fn refused(error: &InputError, path: &str, language: Language) -> Refusal {
    let message = match &error.problem {
        Problem::OutOfRange {
            value,
            unit,
            min,
            max,
            reason,
        } => {
            let unit = if unit.is_empty() {
                String::new()
            } else {
                format!(" {unit}")
            };
            let number = |x: &f64| language.number(&x.to_string());
            language.fill(
                "{} is outside the valid range {} to {} ({})",
                &[
                    &(number(value) + &unit),
                    &number(min),
                    &(number(max) + &unit),
                    language.text(reason),
                ],
            )
        }
        Problem::Invalid { text, values } => {
            let values: Vec<String> = values.iter().map(|value| language.number(value)).collect();
            let values: Vec<&str> = values.iter().map(String::as_str).collect();
            language.fill(text, &values)
        }
    };
    Refusal::new(format!("{path}.{}", error.field), message)
}

/// What came out for one part of the design.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Outcome {
    /// The outcome of the comparisons.
    pub status: Status,
    /// The calculations.
    pub calculations: Vec<Calculation>,
    /// The comparisons with the limits.
    pub checks: Vec<Check>,
    /// Keys of the results that have no limit.
    pub without_limit: Vec<String>,
}

fn evaluate_element(
    element: &Element,
    fingerprint: &str,
    path: &str,
    language: Language,
) -> Result<ElementResult, Vec<Refusal>> {
    let Outcome {
        status,
        calculations,
        checks,
        without_limit,
    } = work_out(&element.work, path, language)?;
    Ok(ElementResult {
        id: element.id.clone(),
        name: element.name.clone(),
        alignment: element.alignment.clone(),
        input_fingerprint: fingerprint.to_owned(),
        status,
        calculations,
        checks,
        without_limit,
    })
}

/// Calculates one part of the design, which needs no element of Builder, and compares the results with its limits.
///
/// # Errors
///
/// Every reason why it is refused.
pub fn evaluate_work(work: &Work, language: Language) -> Result<Outcome, Vec<Refusal>> {
    work_out(work, "", language)
}

/// The same with a path that stands before the paths of the refusals.
pub(crate) fn work_out(work: &Work, path: &str, language: Language) -> Result<Outcome, Vec<Refusal>> {
    let calculated = calculated(work, path, language)?;
    let (checks, refusals) = compare_limits(&work.limits, &calculated, &member(path, "limits"), language);
    if refusals.is_empty() {
        let checks: Vec<Check> = checks.into_iter().map(|(_, check)| check).collect();
        Ok(Outcome {
            status: status_of(&checks),
            calculations: calculated.iter().map(|done| written(done, language)).collect(),
            without_limit: without_limit(&calculated, &checks),
            checks,
        })
    } else {
        Err(refusals)
    }
}

/// Every calculation of a part of the design, or every reason why one of them is refused.
pub(crate) fn calculated(
    work: &Work,
    path: &str,
    language: Language,
) -> Result<Vec<Calculated>, Vec<Refusal>> {
    let mut refusals = Vec::new();
    let mut calculated = Vec::new();
    let mut take = |name: &str, outcome: Result<Calculated, Vec<InputError>>| match outcome {
        Ok(done) => calculated.push(done),
        Err(errors) => {
            let path = member(path, name);
            refusals.extend(errors.iter().map(|error| refused(error, &path, language)));
        }
    };
    if let Some(input) = &work.substructure {
        take("substructure", calculate_substructure(input, language));
    }
    if let Some(input) = &work.track {
        take("track", calculate_track(input, language));
    }
    if let Some(input) = &work.welded_rail {
        take("welded_rail", calculate_welded_rail(input, language));
    }
    if refusals.is_empty() {
        Ok(calculated)
    } else {
        Err(refusals)
    }
}

/// Compares the results with the limits. Each comparison has the number of its limit.
pub(crate) fn compare_limits(
    limits: &[Limit],
    calculated: &[Calculated],
    path: &str,
    language: Language,
) -> (Vec<(usize, Check)>, Vec<Refusal>) {
    let mut checks = Vec::new();
    let mut refusals = Vec::new();
    for (i, limit) in limits.iter().enumerate() {
        match check_limit(limit, calculated, language) {
            Ok(check) => checks.push((i, check)),
            Err(message) => refusals.push(Refusal::new(format!("{path}[{i}]"), message)),
        }
    }
    (checks, refusals)
}

/// The outcome of the comparisons of one part of the design.
pub(crate) fn status_of(checks: &[Check]) -> Status {
    if checks.is_empty() {
        Status::NotChecked
    } else if checks.iter().all(|check| check.status == Status::Passed) {
        Status::Passed
    } else {
        Status::NotPassed
    }
}

/// Keys of the results that nothing was compared with.
pub(crate) fn without_limit(calculated: &[Calculated], checks: &[Check]) -> Vec<String> {
    let found = calculated.iter().flat_map(|calculation| &calculation.found);
    let keys = found.map(|found| &found.item.key);
    keys.filter(|key| !checks.iter().any(|check| check.result == **key))
        .cloned()
        .collect()
}

/// The results that can have a limit, each one with its key, its label and the units of a limit, its own unit first.
pub(crate) fn can_have_limit(
    done: &Calculated,
    language: Language,
) -> Vec<(String, String, Vec<&'static str>)> {
    let found = done.found.iter().filter(|found| found.can_have_limit);
    found
        .map(|found| {
            let item = translated(found.item.clone(), language);
            let mut units: Vec<_> = found.dimension.units.iter().map(|unit| unit.0).collect();
            units.sort_by_key(|unit| *unit != item.value.unit);
            (item.key, item.label, units)
        })
        .collect()
}

/// A calculation as the result document has it.
pub(crate) fn written(done: &Calculated, language: Language) -> Calculation {
    let items = done.found.iter().map(|found| found.item.clone());
    Calculation {
        kind: done.kind.to_owned(),
        methods: done.methods.iter().copied().map(describe).collect(),
        results: items.map(|item| translated(item, language)).collect(),
        notes: done.notes.clone(),
    }
}

/// The label of a result in a language. The one of a layer holds its name and is already made in it.
fn translated(mut item: ResultItem, language: Language) -> ResultItem {
    if let Some(label) = language.find(&item.label) {
        label.clone_into(&mut item.label);
    }
    item
}

fn describe(method: &Method) -> MethodUsed {
    MethodUsed {
        id: method.id.to_owned(),
        title: method.title.to_owned(),
        formula: methods::on_one_line(method),
        source: method.source.to_owned(),
        validity: method.validity.to_owned(),
    }
}

fn check_limit(limit: &Limit, calculated: &[Calculated], language: Language) -> Result<Check, String> {
    let all = || calculated.iter().flat_map(|calculation| &calculation.found);
    let Some(found) = all().find(|found| found.item.key == limit.result) else {
        let known: Vec<&str> = all()
            .filter(|found| found.can_have_limit)
            .map(|found| found.item.key.as_str())
            .collect();
        return Err(language.fill(
            "\"{}\" is not a result of this element; it has {}",
            &[&limit.result, &known.join(", ")],
        ));
    };
    if !found.can_have_limit {
        return Err(language.fill(
            "\"{}\" cannot have a limit, because a share of it has no meaning",
            &[&limit.result],
        ));
    }
    let unit = limit.limit.unit.as_str();
    let allowed = found.dimension.to_si(limit.limit.value, unit)?;
    if !(allowed.is_finite() && allowed > 0.0) {
        let value = language.number(&limit.limit.value.to_string());
        return Err(language.fill("the limit {} {} must be above zero", &[&value, unit]));
    }
    let kind = match limit.kind {
        LimitKind::Max => review::LimitKind::Max,
        LimitKind::Min => review::LimitKind::Min,
    };
    // Both are in SI units, and their dimensions agree.
    let compare = |si: f64| review::compare(si, allowed, kind);
    let outcome = compare(found.si).ok_or_else(|| {
        format!(
            "\"{}\" has no usable value; please report this as a fault",
            limit.result
        )
    })?;
    let exact_fails = found
        .exact_si
        .and_then(compare)
        .is_some_and(|exact| !exact.passed);
    let warning = (outcome.passed && exact_fails).then(|| {
        let text =
            "Kept only with the approximate method: the exact elastic solution (layered_elastic) does not keep this limit.";
        language.text(text).to_owned()
    });
    Ok(Check {
        result: limit.result.clone(),
        kind: limit.kind,
        value: found.dimension.express(found.si, unit)?,
        limit: limit.limit.value,
        unit: unit.to_owned(),
        utilisation: outcome.utilisation,
        status: if outcome.passed {
            Status::Passed
        } else {
            Status::NotPassed
        },
        source: limit.source.clone(),
        note: limit.note.clone(),
        warning,
    })
}

// ------------------------------------------------------------------------------------- the three calculations

/// The ground as the core needs it.
pub(crate) fn ground(input: &SubstructureInput) -> substructure::Substructure {
    substructure::Substructure {
        subgrade_modulus: input.subgrade_modulus.0,
        layers: input
            .layers_from_bottom
            .iter()
            .map(|layer| substructure::Layer {
                thickness: layer.thickness.0,
                modulus: layer.modulus.0,
            })
            .collect(),
        plate_diameter: input.plate_diameter.0,
        method: match input.method {
            SubstructureMethod::Odemark {
                correction_factor,
                poisson_ratio,
            } => substructure::Method::Odemark {
                correction_factor,
                poisson_ratio,
            },
            SubstructureMethod::Ivanov {} => substructure::Method::Ivanov,
            SubstructureMethod::LayeredElastic { poisson_ratio } => {
                substructure::Method::LayeredElastic { poisson_ratio }
            }
        },
    }
}

fn calculate_substructure(
    input: &SubstructureInput,
    language: Language,
) -> Result<Calculated, Vec<InputError>> {
    let ground = ground(input);
    let moduli = substructure::equivalent_moduli(&ground)?;
    let approximate = !matches!(ground.method, substructure::Method::LayeredElastic { .. });
    let exact = if approximate {
        Some(substructure::elastic_comparison(&ground)?)
    } else {
        None
    };

    let mut found = Vec::new();
    let mut distances = Vec::new();
    let surfaces = input.surfaces();
    for (i, (layer, modulus)) in input.layers_from_bottom.iter().zip(&moduli).enumerate() {
        let name = layer.name.as_deref().unwrap_or(&layer.key);
        let exact = exact.as_ref().and_then(|exact| exact.get(i)).copied();
        if let Some(exact) = exact {
            distances.push(format!(
                "{}: {} MPa ({:+.0} %)",
                layer.key,
                language.number(&format!("{:.1}", exact.si() / 1e6)),
                (exact / *modulus - 1.0) * 100.0
            ));
        }
        let label = match (surfaces.get(i + 1).copied().flatten(), layer.kind) {
            (Some(surface), _) => language.text(surface.equivalent_modulus()).to_owned(),
            // A key is no name for a reader, where the kind already says what the layer is.
            (None, Some(_)) if layer.name.is_none() => language.fill(
                "Equivalent deformation modulus on top of layer {} from below",
                &[&(i + 1).to_string()],
            ),
            _ => language.fill("Equivalent deformation modulus on top of {}", &[name]),
        };
        found.push(
            Found::of(
                format!("substructure.equivalent_modulus.{}", layer.key),
                label,
                *modulus,
                "MPa",
            )
            .exact(exact.map(Quantity::si)),
        );
    }
    let mut notes = Vec::new();
    if approximate {
        let nu = match input.method {
            SubstructureMethod::Odemark { poisson_ratio, .. } => poisson_ratio,
            _ => substructure::COMPARISON_POISSON_RATIO,
        };
        notes.push(language.fill(
            "For comparison, the exact elastic solution (layered_elastic, Poisson's ratio {}) gives {}.",
            &[&language.number(&nu.to_string()), &distances.join("; ")],
        ));
    }
    let note = "The moduli are those of the input: whether the ground and the compacted layers reach them must be shown \
                by tests on site. Frost, water and settlement over time are not covered.";
    notes.push(language.text(note).to_owned());
    Ok(Calculated {
        kind: "substructure",
        methods: vec![ground.method.info()],
        found,
        notes,
    })
}

/// The track as the core needs it.
pub(crate) fn track_of(input: &TrackInput) -> track::Track {
    let dynamic = match input.dynamic {
        DynamicInput::Eisenmann {
            speed,
            track_condition,
            certainty_rail,
            certainty_ballast,
            certainty_formation,
        } => Dynamic::Eisenmann {
            speed: speed.0,
            track_condition,
            certainty_rail,
            certainty_ballast,
            certainty_formation,
        },
        DynamicInput::Given {
            rail,
            ballast,
            formation,
        } => Dynamic::Given {
            rail,
            ballast,
            formation,
        },
    };
    let under_ballast = match input.under_ballast {
        UnderBallastInput::LoadSpread { angle } => under_ballast::Method::LoadSpread { angle: angle.0 },
        UnderBallastInput::Boussinesq {} => under_ballast::Method::Boussinesq,
    };
    track::Track {
        rail: track::Rail {
            elasticity: input.rail.elasticity.0,
            second_moment: input.rail.second_moment.0,
            section_modulus_foot: input.rail.section_modulus_foot.0,
            section_modulus_head: input.rail.section_modulus_head.map(|head| head.0),
        },
        sleeper_spacing: input.sleeper_spacing.0,
        contact_width: input.contact_width.0,
        contact_length: input.contact_length.0,
        rail_distance: input.rail_distance.0,
        foundation: match input.foundation {
            FoundationInput::TrackModulus { modulus } => track::Foundation::TrackModulus(modulus.0),
            FoundationInput::SupportStiffness { stiffness } => {
                track::Foundation::SupportStiffness(stiffness.0)
            }
            FoundationInput::BeddingModulus { modulus } => track::Foundation::BeddingModulus(modulus.0),
        },
        ballast_thickness: input.ballast_thickness.0,
        under_ballast,
        wheels: input
            .wheels
            .iter()
            .map(|wheel| track::Wheel {
                position: wheel.position.0,
                load: wheel.load.0,
            })
            .collect(),
        dynamic,
    }
}

fn calculate_track(input: &TrackInput, language: Language) -> Result<Calculated, Vec<InputError>> {
    let track = track_of(input);
    let result = track::calculate(&track)?;
    let mut found = vec![
        Found::of(
            "track.rail_deflection",
            "Greatest deflection of the rail",
            result.deflection.value,
            "mm",
        )
        .at(result.deflection.position),
        Found::of(
            "track.rail_uplift",
            "Greatest uplift of the rail beside the wheels",
            result.uplift.value,
            "mm",
        )
        .at(result.uplift.position),
        Found::of(
            "track.rail_moment_sagging",
            "Greatest bending moment with tension in the rail foot",
            result.sagging_moment.value,
            "kN.m",
        )
        .at(result.sagging_moment.position),
        Found::of(
            "track.rail_moment_hogging",
            "Greatest bending moment with tension in the rail head",
            result.hogging_moment.value,
            "kN.m",
        )
        .at(result.hogging_moment.position),
        Found::of(
            "track.rail_foot_stress",
            "Bending stress in the rail foot",
            result.foot_stress,
            "MPa",
        )
        .at(result.sagging_moment.position),
    ];
    if let Some(stress) = result.head_stress {
        found.push(Found::of(
            "track.rail_head_stress",
            "Bending stress in the rail head",
            stress,
            "MPa",
        ));
    }
    found.extend([
        Found::of(
            "track.sleeper_load",
            "Greatest load of a sleeper from one rail",
            result.sleeper_load,
            "kN",
        )
        .at(result.deflection.position),
        Found::of(
            "track.contact_pressure",
            "Pressure between the sleeper and the ballast",
            result.contact_pressure,
            "kPa",
        ),
        Found::of(
            "track.pressure_under_ballast",
            "Vertical pressure under the ballast",
            result.pressure_under_ballast,
            "kPa",
        ),
        Found::of(
            "track.characteristic_length",
            "Characteristic length of the rail on its support",
            result.characteristic_length,
            "m",
        )
        .without_limit(),
        Found::of::<CoreTrackModulus>(
            "track.track_modulus",
            "Track modulus for one rail",
            result.track_modulus,
            "MN/m2",
        )
        .without_limit(),
        Found::number(
            "track.dynamic_factor_rail",
            "Dynamic factor for rail and sleeper",
            result.factors.rail,
        )
        .without_limit(),
        Found::number(
            "track.dynamic_factor_ballast",
            "Dynamic factor for the pressure on the ballast",
            result.factors.ballast,
        )
        .without_limit(),
        Found::number(
            "track.dynamic_factor_formation",
            "Dynamic factor for the pressure under the ballast",
            result.factors.formation,
        )
        .without_limit(),
    ]);
    let ratio = track.sleeper_spacing / result.characteristic_length;
    let bending_only =
        "The stresses are from vertical bending only: thermal stress, residual stress, lateral bending and \
                        the contact of wheel and rail are not added.";
    let notes = vec![
        language.fill(
            "The support is taken as evenly spread. On separate sleepers the moment is up to 3 %, 6 % and 9 % greater at \
             a spacing of 0.6, 0.8 and 1.0 characteristic lengths, when a wheel stands midway between two sleepers; \
             here the spacing is {}.",
            &[&language.number(&format!("{ratio:.2}"))],
        ),
        language.text(bending_only).to_owned(),
    ];
    let methods = vec![
        &track::ZIMMERMANN,
        track.dynamic.info(),
        track.under_ballast.info(),
    ];
    Ok(Calculated {
        kind: "track",
        methods,
        found,
        notes,
    })
}

/// The welded rail as the core needs it.
pub(crate) fn welded_rail_of(input: &WeldedRailInput) -> welded_rail::WeldedRail {
    let neutral = match input.neutral {
        NeutralInput::Given { temperature } => welded_rail::Neutral::Given(temperature.0),
        NeutralInput::Tensioning {
            rail_temperature,
            freed_length,
            extension,
        } => welded_rail::Neutral::Tensioning {
            rail_temperature: rail_temperature.0,
            freed_length: freed_length.0,
            extension: extension.0,
        },
    };
    let resistance = match input.resistance {
        ResistanceInput::Constant { resistance } => welded_rail::Resistance::Constant {
            resistance: resistance.0,
        },
        ResistanceInput::ElasticPlastic {
            resistance,
            elastic_displacement,
        } => welded_rail::Resistance::ElasticPlastic {
            resistance: resistance.0,
            elastic_displacement: elastic_displacement.0,
        },
    };
    welded_rail::WeldedRail {
        elasticity: input.rail.elasticity.0,
        area: input.rail.area.0,
        expansion: input.rail.expansion.0,
        neutral,
        lowest_temperature: input.lowest_temperature.0,
        highest_temperature: input.highest_temperature.0,
        resistance,
        rail_length: input.rail_length.0,
    }
}

fn calculate_welded_rail(input: &WeldedRailInput, language: Language) -> Result<Calculated, Vec<InputError>> {
    let rail = welded_rail_of(input);
    let result = welded_rail::calculate(&rail)?;
    let found = vec![
        Found::of::<Temperature>(
            "welded_rail.neutral_temperature",
            "Neutral temperature",
            result.neutral_temperature,
            "degC",
        )
        .without_limit(),
        Found::of(
            "welded_rail.tensile_force",
            "Greatest tensile thermal force in one rail",
            result.tensile_force,
            "kN",
        ),
        Found::of(
            "welded_rail.compressive_force",
            "Greatest compressive thermal force in one rail",
            result.compressive_force,
            "kN",
        ),
        Found::of(
            "welded_rail.tensile_stress",
            "Greatest tensile thermal stress",
            result.tensile_stress,
            "MPa",
        ),
        Found::of(
            "welded_rail.compressive_stress",
            "Greatest compressive thermal stress",
            result.compressive_stress,
            "MPa",
        ),
        Found::of(
            "welded_rail.breathing_length",
            "Breathing length at a free end",
            result.breathing_length,
            "m",
        ),
        Found::of(
            "welded_rail.end_movement",
            "Greatest movement of a free end",
            result.end_movement,
            "mm",
        ),
        Found::of(
            "welded_rail.break_gap",
            "Gap after a rail break at the lowest temperature",
            result.break_gap,
            "mm",
        ),
    ];
    let mut notes =
        vec!["The compressive force says nothing about buckling: the lateral stability of the track is not calculated."];
    if !result.full_break_gap {
        notes.push("The rail is shorter than four breathing lengths, so the gap after a break is at most the one given.");
    }
    let notes = notes
        .into_iter()
        .map(|note| language.text(note).to_owned())
        .collect();
    let methods = vec![
        &welded_rail::THERMAL_FORCE,
        rail.neutral.info(),
        rail.resistance.info(),
    ];
    Ok(Calculated {
        kind: "welded_rail",
        methods,
        found,
        notes,
    })
}

/// The keys of the results with the bits of their numbers in SI units, before they are written in another unit.
#[cfg(test)]
pub(crate) fn si_of_every_result(work: &Work) -> Vec<(String, u64)> {
    let english = Language::English;
    let calculated = [
        work.substructure
            .as_ref()
            .map(|input| calculate_substructure(input, english)),
        work.track.as_ref().map(|input| calculate_track(input, english)),
        work.welded_rail
            .as_ref()
            .map(|input| calculate_welded_rail(input, english)),
    ];
    let found = calculated
        .into_iter()
        .flatten()
        .flatten()
        .flat_map(|done| done.found);
    found.map(|found| (found.item.key, found.si.to_bits())).collect()
}
