//! The calculations of one part of the design, step by step.

use coypu_designer_core::error::InputError;
use coypu_designer_core::method::Method;
use coypu_designer_core::trace::Trace;
use coypu_designer_core::{substructure, track, welded_rail};
use coypu_designer_sheet::language::Language;
use coypu_designer_sheet::methods::{describe, Described};
use coypu_designer_sheet::steps::{capitalised, sheet, Origin, Step};
use serde::Serialize;

use crate::calculate::{ground, refused, track_of, welded_rail_of};
use crate::input::{member, Refusal, Work};

/// One calculation with every step.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CalculationSheet {
    /// `substructure`, `track` or `welded_rail`.
    #[serde(rename = "type")]
    pub kind: &'static str,
    /// The methods with their sources and validity ranges.
    pub methods: Vec<Described>,
    /// The steps, in the order of the calculation.
    pub steps: Vec<Step>,
    /// Which step gives which result.
    pub results: Vec<ResultStep>,
    /// Whether every shown formula gives the calculated number when it is worked out again, to the last bit.
    pub same: bool,
}

/// The step that gives a result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ResultStep {
    /// The key of the result.
    pub key: String,
    /// The number of the step.
    pub step: usize,
}

/// Writes the steps of every calculation of a part of the design.
///
/// # Errors
///
/// Every reason why it is refused, as [`crate::evaluate`].
pub fn sheets(work: &Work, language: Language) -> Result<Vec<CalculationSheet>, Vec<Refusal>> {
    sheets_at(work, "", language)
}

pub(crate) fn sheets_at(
    work: &Work,
    path: &str,
    language: Language,
) -> Result<Vec<CalculationSheet>, Vec<Refusal>> {
    let mut sheets = Vec::new();
    let mut refusals = Vec::new();
    let mut lowest = None;
    let mut take = |kind: &'static str,
                    methods: Vec<&'static Method>,
                    recorded: Result<Trace, Vec<InputError>>,
                    layer: &dyn Fn(usize) -> (String, Option<String>)| {
        let trace = match recorded {
            Ok(trace) => trace,
            Err(errors) => {
                let path = member(path, kind);
                refusals.extend(errors.iter().map(|error| refused(error, &path, language)));
                return;
            }
        };
        let sheet = sheet(&trace, language, &|i| layer(i).1);
        let same = sheet.is_same();
        let results = sheet.results.iter().map(|found| ResultStep {
            key: match found.layer {
                Some(i) => format!("{kind}.{}.{}", found.key, layer(i).0),
                None => format!("{kind}.{}", found.key),
            },
            step: found.step,
        });
        sheets.push(CalculationSheet {
            kind,
            methods: methods
                .into_iter()
                .map(|method| describe(method, language))
                .collect(),
            results: results.collect(),
            steps: sheet.steps,
            same,
        });
    };
    let no_layer = |_: usize| (String::new(), None);
    if let Some(input) = &work.substructure {
        let ground = ground(input);
        let layer = |i: usize| {
            let layer = input.layers_from_bottom.get(i);
            let key = layer.map(|layer| layer.key.clone()).unwrap_or_default();
            (key, layer.and_then(|layer| layer.name.clone()))
        };
        let recorded = substructure::trace(&ground).map(|(_, trace)| trace);
        take("substructure", vec![ground.method.info()], recorded, &layer);
        lowest = input.surfaces().first().copied().flatten();
    }
    if let Some(input) = &work.track {
        let track = track_of(input);
        let methods = vec![
            &track::ZIMMERMANN,
            track.dynamic.info(),
            track.under_ballast.info(),
        ];
        take(
            "track",
            methods,
            track::trace(&track).map(|(_, trace)| trace),
            &no_layer,
        );
    }
    if let Some(input) = &work.welded_rail {
        let rail = welded_rail_of(input);
        let methods = vec![
            &welded_rail::THERMAL_FORCE,
            rail.neutral.info(),
            rail.resistance.info(),
        ];
        take(
            "welded_rail",
            methods,
            welded_rail::trace(&rail).map(|(_, trace)| trace),
            &no_layer,
        );
    }
    if let Some(surface) = lowest {
        // The core knows no kinds of layers, so its text for this modulus fits every surface. Here the surface is known.
        for step in sheets.iter_mut().flat_map(|sheet| &mut sheet.steps) {
            if matches!(&step.origin, Origin::Input { field } if field == "subgrade_modulus") {
                step.meaning = capitalised(language.text(surface.modulus_below()));
            }
        }
    }
    if refusals.is_empty() {
        Ok(sheets)
    } else {
        Err(refusals)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::calculate::si_of_every_result;
    use crate::test_parts::{every_kind, work};

    /// The steps show the calculation that gives the results, not another one.
    #[test]
    fn the_steps_give_the_results_to_the_last_bit() {
        for value in every_kind() {
            let work = work(&value);
            // The steps follow the calculation, the results what a reader looks for first.
            let shown: BTreeMap<String, u64> = sheets(&work, Language::English)
                .unwrap()
                .iter()
                .flat_map(|sheet| {
                    let bits = |found: &ResultStep| sheet.steps[found.step].si.to_bits();
                    sheet
                        .results
                        .iter()
                        .map(move |found| (found.key.clone(), bits(found)))
                })
                .collect();
            assert_eq!(
                shown,
                si_of_every_result(&work).into_iter().collect(),
                "in {value}"
            );
        }
    }
}
