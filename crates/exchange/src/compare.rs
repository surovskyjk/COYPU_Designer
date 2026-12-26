//! Which results still belong to their input.

use crate::input::{Alignment, EntityId, Input};
use crate::result::ResultDocument;

/// Whether a result still belongs to its input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// The result was calculated from this input.
    Current,
    /// The input of the element has changed since.
    OutOfDate,
    /// The input holds the element, the result does not.
    NoResult,
    /// The result holds the element, the input does not.
    NotInInput,
}

/// The state of one element.
#[derive(Clone, Debug, PartialEq)]
pub struct ElementState {
    /// The element's id.
    pub id: EntityId,
    /// Its place.
    pub alignment: Alignment,
    /// The state.
    pub state: State,
}

/// Compares the fingerprints, element by element: first all elements of the input, then those that only the result
/// holds. An element is the same one when its id, alignment and station range agree.
#[must_use]
pub fn compare(input: &Input, result: &ResultDocument) -> Vec<ElementState> {
    let mut states = Vec::new();
    for (element, fingerprint) in input.document.elements.iter().zip(&input.element_fingerprints) {
        let state = match result
            .elements
            .iter()
            .find(|r| r.id == element.id && r.alignment == element.alignment)
        {
            Some(found) if found.input_fingerprint == *fingerprint => State::Current,
            Some(_) => State::OutOfDate,
            None => State::NoResult,
        };
        states.push(ElementState {
            id: element.id.clone(),
            alignment: element.alignment.clone(),
            state,
        });
    }
    for element in &result.elements {
        let known = input
            .document
            .elements
            .iter()
            .any(|e| e.id == element.id && e.alignment == element.alignment);
        if !known {
            states.push(ElementState {
                id: element.id.clone(),
                alignment: element.alignment.clone(),
                state: State::NotInInput,
            });
        }
    }
    states
}
