//! Help while somebody writes a widget (HTML, CSS and JavaScript), a
//! mini-app (JSX) or a page (MDX): what fits at a place, what a word is,
//! what a call takes, and what is wrong. The code editors of the admin pages
//! ask it as WebAssembly (feature `web`) and `losos lsp` links it.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod answer;
mod api;
mod draft;
mod expression;
mod format;
mod keys;
mod kind;
mod names;
mod page;
mod reader;
mod script;
mod style;
#[cfg(test)]
mod tests;
mod token;
mod value;
#[cfg(feature = "web")]
mod web;

pub use draft::Draft;
pub use expression::Expression;
pub use format::Format;
pub use keys::Keys;
pub use page::PageFile;
