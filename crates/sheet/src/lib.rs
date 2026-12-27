//! The calculation sheet: what COYPU Designer calculated, in the form in which people check it.
//!
//! The core gives each formula together with the text of its code ([`read`]). This crate brings it into the form of print
//! ([`arrange`]), sets it ([`math`]) and writes it as [`mathml`], [`latex`] or plain [`text`]. [`steps`] does the same with
//! the record of a whole calculation: every step with its formula, its values, and the proof that the shown formula
//! gives the calculated number.
//!
//! See `docs/adr/0005-formulas.md`.

#![forbid(unsafe_code)]

pub mod arrange;
pub mod language;
pub mod latex;
pub mod math;
pub mod mathml;
pub mod methods;
pub mod read;
pub mod steps;
pub mod text;
pub mod value;
