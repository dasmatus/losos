//! What a code editor asks of a language while somebody writes, and what it
//! is told. A language answers in these types; an answer carries the key its
//! description is kept under in the web catalogue, so the page and
//! `losos lsp` both say it in the person's own language.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod answers;
mod flaw;
mod json;
mod language;
mod place;
mod sort;
#[cfg(test)]
mod tests;

pub use answers::{Call, Hover, Offer, Offers, Part};
pub use flaw::{Flaw, Severity};
pub use language::Language;
pub use place::Place;
pub use sort::Sort;
