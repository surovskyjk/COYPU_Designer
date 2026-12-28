//! Calculations for railway track and substructure.
//!
//! The crate is `no_std`, so the compiler itself rules out file and network access. Every quantity carries its
//! dimension in its type ([`units`]), and every public calculation refuses input outside its validity range with
//! an [`error::InputError`] that names the field.
//!
//! All elementary functions come from `libm`, not from the operating system, so the same input gives the same
//! bits on Windows and Linux.
//!
//! The results must be checked by a qualified person. What is proven, and to which tolerance, is in
//! `docs/verification.md`.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod dynamic;
pub mod error;
pub mod formula;
pub mod method;
pub mod review;
pub mod substructure;
pub mod trace;
pub mod track;
pub mod under_ballast;
pub mod units;
pub mod welded_rail;

mod elastic;
mod numeric;
