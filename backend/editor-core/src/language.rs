//! One text in one language.

use alloc::vec::Vec;

use crate::{Call, Flaw, Hover, Offers, Part, Place};

/// A text being written, read as far as it can be. `at` is an offset in
/// UTF-16 units.
pub trait Language {
    /// Between lines and offsets of this text.
    fn place(&self) -> Place<'_>;

    /// What an editor calls the language, for coloured code in a hover.
    fn fence(&self) -> &'static str;

    /// What can stand at a place, or nothing where it is free text.
    fn offers(&self, at: usize) -> Option<Offers>;

    /// What the word at a place is.
    fn hover(&self, at: usize) -> Option<Hover>;

    /// The call a place is inside the brackets of.
    fn call(&self, at: usize) -> Option<Call>;

    /// Whether a letter just typed before a place opens the list there, or
    /// nothing where what fits decides that.
    fn opens(&self, _at: usize, _typed: &str) -> Option<bool> {
        None
    }

    fn flaws(&self) -> Vec<Flaw>;

    /// The parts for the outline.
    fn parts(&self) -> Vec<Part> {
        Vec::new()
    }
}
