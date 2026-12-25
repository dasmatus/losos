//! From bytes of a part to the places an editor counts in.

use alloc::{string::String, vec::Vec};
use core::ops::Range;

use losos_editor_core::{Offer, Offers, Place, Sort};

/// A part of a text that is read by itself: a script in a page, or the whole.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub(crate) struct Within<'a> {
    whole: Place<'a>,
    /// The byte the part starts at.
    base: usize,
}

impl Within<'_> {
    pub(crate) fn range(self, bytes: &Range<usize>) -> Range<usize> {
        self.whole
            .range(self.base + bytes.start, self.base + bytes.end)
    }

    /// The suggestions that replace the letters from `from` to `at`.
    pub(crate) fn offers(self, from: usize, at: usize, offers: Vec<Offer>) -> Option<Offers> {
        (!offers.is_empty()).then(|| Offers::new(self.range(&(from..at)), offers))
    }

    /// Texts to choose from, each with the key of its description.
    pub(crate) fn texts(
        texts: &[String],
        sort: Sort,
        about: impl Fn(&str) -> Option<String>,
    ) -> Vec<Offer> {
        let offers = texts.iter().map(|text| {
            Offer::build()
                .name(text.clone())
                .sort(sort)
                .shape(text.clone())
                .snippet(text.clone())
                .about(about(text))
                .done()
        });
        offers.collect()
    }
}
