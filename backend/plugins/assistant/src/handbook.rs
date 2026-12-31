//! The box's own handbook, which an ask is looked up in before the model
//! reads it. The files are the handbook package's, read-only in the store.

use alloc::format;
use alloc::vec::Vec;
use losos_handbook_core::{Found, Handbook, Language};
use losos_plugin::{Config, Fs, Log};

use crate::model::{Ask, Place};

/// Where the handbook's parts are kept.
pub(crate) struct Shelf;

impl Shelf {
    /// The parts that belong to the question, in the page's language first.
    /// A box without the handbook, or with a file that cannot be read, asks
    /// the model without it.
    pub(crate) fn find(ask: &Ask) -> Option<Found> {
        let folder = Config::get_or("handbook", "");
        if folder.is_empty() {
            return None;
        }
        Handbook::first(ask.question(), Language::of(ask.lang()), |language| {
            let path = format!("{folder}/{}", language.file());
            Fs::read(&path)
                .inspect_err(|why| Log::warn(&format!("the handbook at {path}: {why}")))
                .ok()
        })
    }

    pub(crate) fn places(found: Option<&Found>) -> Vec<Place> {
        found.map_or_default(|found| {
            found
                .places()
                .into_iter()
                .map(|part| Place::new(part.title().clone(), part.href().clone()))
                .collect()
        })
    }
}
