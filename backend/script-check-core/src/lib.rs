//! Finds the mistakes in a mini-app's JSX and in a widget's scripts, each
//! with the place it stands at.
//!
//! The names and the sentences are `losos_documents_core::app_source`.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod app;
mod collections;
mod early;
mod found;
mod modules;
mod names;
mod syntax;
#[cfg(test)]
mod tests;

pub use app::AppCheck;
pub use found::Found;
pub use syntax::Syntax;
