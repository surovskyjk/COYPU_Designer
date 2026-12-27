//! One item of a calculation file on the screen: every calculation for itself, also while another one is unfinished.

use std::collections::HashSet;

use coypu_designer_sheet::language::Language;
use serde::Serialize;
use serde_json::Value;

use crate::calculate::{calculated, compare_limits, status_of, without_limit, written, Calculated};
use crate::calculation::Item;
use crate::input::{check_work, strictly, Limit, Refusal, Work};
use crate::result::{Calculation, Check, Status};
use crate::sheet::{sheets_at, CalculationSheet};
use crate::structure::Findings;

/// What an item gives as it stands.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ItemOutcome {
    /// The outcome of the comparisons; none while something is unfinished or refused, so that nobody takes a part for
    /// the whole.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<Status>,
    /// The calculations that the item has.
    pub parts: Vec<PartOutcome>,
    /// The comparisons.
    pub checks: Vec<NumberedCheck>,
    /// Keys of the results that have no limit.
    pub without_limit: Vec<String>,
    /// What is wrong with a limit.
    pub refusals: Vec<Refusal>,
    /// The fields that a limit still needs.
    pub missing: Vec<String>,
}

/// One calculation of an item.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PartOutcome {
    /// `substructure`, `track` or `welded_rail`.
    #[serde(rename = "type")]
    pub kind: &'static str,
    /// The fields that it still needs.
    pub missing: Vec<String>,
    /// Why it is refused.
    pub refusals: Vec<Refusal>,
    /// The results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calculation: Option<Calculation>,
    /// The steps.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sheet: Option<CalculationSheet>,
}

/// A comparison with the number of its limit in the item.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NumberedCheck {
    /// The number of the limit, from 0.
    pub number: usize,
    /// The comparison.
    #[serde(flatten)]
    pub check: Check,
}

impl Item {
    /// Calculates what can be calculated and says what the rest needs. Paths in the answer begin in the item.
    #[must_use]
    pub fn evaluate(&self, language: Language) -> ItemOutcome {
        let (limits, parts): (Vec<_>, Vec<_>) = self
            .examine("", language)
            .into_iter()
            .partition(|(name, _)| *name == "limits");

        let mut all = Vec::new();
        let parts: Vec<PartOutcome> = parts
            .into_iter()
            .map(|(kind, findings)| self.evaluate_part(kind, findings, language, &mut all))
            .collect();

        // Only finished limits are compared, each one with its number.
        let mut missing = Vec::new();
        let mut refusals = Vec::new();
        let mut numbered: Vec<(usize, Limit)> = Vec::new();
        for (i, (_, findings)) in limits.into_iter().enumerate() {
            let limit = self.limits.as_ref().and_then(|limits| limits.get(i));
            match limit.map(|limit| finished::<Limit>(limit, findings, &format!("limits[{i}]"))) {
                Some(Ok(limit)) => numbered.push((i, limit)),
                Some(Err(findings)) => {
                    refusals.extend(findings.refusals);
                    missing.extend(findings.missing);
                }
                None => {}
            }
        }
        let mut known = HashSet::new();
        numbered.retain(|(i, limit)| {
            let new = known.insert((limit.result.clone(), limit.kind));
            if !new {
                let text = "an earlier limit has the same result and kind";
                refusals.push(Refusal::new(format!("limits[{i}]"), language.text(text)));
            }
            // A limit for a calculation that is unfinished waits for it.
            let waits = |part: &PartOutcome| {
                part.calculation.is_none() && limit.result.split('.').next() == Some(part.kind)
            };
            new && !parts.iter().any(waits)
        });
        let mut checks = Vec::new();
        for (i, limit) in &numbered {
            let (found, wrong) = compare_limits(core::slice::from_ref(limit), &all, "", language);
            checks.extend(
                found
                    .into_iter()
                    .map(|(_, check)| NumberedCheck { number: *i, check }),
            );
            let path = format!("limits[{i}].result");
            refusals.extend(
                wrong
                    .into_iter()
                    .map(|refusal| Refusal::new(&*path, refusal.message)),
            );
        }

        let plain: Vec<Check> = checks.iter().map(|check| check.check.clone()).collect();
        let whole = !parts.is_empty()
            && refusals.is_empty()
            && missing.is_empty()
            && parts.iter().all(|part| part.calculation.is_some());
        ItemOutcome {
            status: whole.then(|| status_of(&plain)),
            without_limit: without_limit(&all, &plain),
            parts,
            checks,
            refusals,
            missing,
        }
    }

    fn evaluate_part(
        &self,
        kind: &'static str,
        findings: Findings,
        language: Language,
        all: &mut Vec<Calculated>,
    ) -> PartOutcome {
        let stopped = |findings: Findings| PartOutcome {
            kind,
            missing: findings.missing,
            refusals: findings.refusals,
            calculation: None,
            sheet: None,
        };
        let Some(value) = self.part(kind) else {
            return stopped(findings);
        };
        if !findings.refusals.is_empty() || !findings.missing.is_empty() {
            return stopped(findings);
        }
        let mut members = serde_json::Map::new();
        members.insert(kind.to_owned(), value.clone());
        let done = strictly::<Work, _>(Value::Object(members)).and_then(|work| {
            let mut refusals = Vec::new();
            check_work(&work, "", language, &mut refusals);
            if !refusals.is_empty() {
                return Err(refusals);
            }
            let calculated = calculated(&work, "", language)?;
            let sheet = sheets_at(&work, "", language)?.pop();
            let calculation = calculated.first().map(|done| written(done, language));
            all.extend(calculated);
            Ok((calculation, sheet))
        });
        match done {
            Ok((calculation, sheet)) => PartOutcome {
                calculation,
                sheet,
                ..stopped(Findings::default())
            },
            Err(refusals) => stopped(Findings {
                refusals,
                missing: Vec::new(),
            }),
        }
    }
}

/// A limit that can be compared, or what it lacks.
fn finished<T: serde::de::DeserializeOwned>(
    value: &Value,
    findings: Findings,
    path: &str,
) -> Result<T, Findings> {
    if !findings.refusals.is_empty() || !findings.missing.is_empty() {
        return Err(findings);
    }
    strictly(value).map_err(|refusals| Findings {
        refusals: refusals
            .into_iter()
            .map(|refusal| Refusal::new(format!("{path}.{}", refusal.path), refusal.message))
            .collect(),
        missing: Vec::new(),
    })
}
