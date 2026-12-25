//! The rules an administrator writes for passwords on a box, in a small
//! language on Rhai: `rule "At least 16 characters" { password.len() >= 16 }`.
//! lososd decides with this crate and the admin pages show its answers from
//! the same code. The language is in the handbook,
//! `handbook/docs/reference/password-rules.md`.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod assist;
mod engine;
mod examples;
mod flaw;
mod limits;
mod old;
mod patterns;
mod program;
mod rules;
mod setting;
#[cfg(test)]
mod tests;
mod text;
#[cfg(feature = "web")]
mod web;
mod words;

pub use assist::{Assist, Call, Hover, Kind, Offer, Offers, Place, Sentence, Sort, Word};
pub use examples::Example;
pub use flaw::Flaw;
pub use program::{Outcome, Program};
pub use rules::PasswordRules;
pub use setting::Setting;
