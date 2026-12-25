//! `|` stands for the cursor in the texts of these tests.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use losos_editor_core::{Flaw, Language, Offers};

use crate::{Sheet, Table, Tex};

mod keys;
mod sheets;
mod tex;

struct Written;

impl Written {
    /// A text without its cursor, and where that was.
    fn at(text: &str) -> (String, usize) {
        let (before, after) = text.split_once('|').expect("a cursor");
        (before.to_string() + after, before.encode_utf16().count())
    }

    /// A formula in a sheet of four columns and nine rows.
    fn sheet(text: &str) -> Sheet {
        let table = r#"{"columns": [{"name": "Item", "text": true}, {"name": "Unit price"},
            {"name": "Qty"}, {"name": "Total", "formulas": true}], "last": 9}"#;
        Sheet::new(text.to_string(), Table::read(table))
    }

    fn in_sheet(text: &str) -> Option<Offers> {
        let (text, at) = Written::at(text);
        Written::sheet(&text).offers(at)
    }

    fn in_tex(text: &str) -> Option<Offers> {
        let (text, at) = Written::at(text);
        Tex::new(text).offers(at)
    }

    fn names(offers: Option<Offers>) -> Vec<String> {
        let offers = offers
            .map(Offers::into_parts)
            .map_or(Vec::new(), |(_, offers)| offers);
        offers.iter().map(|offer| offer.name().clone()).collect()
    }

    /// What choosing a name writes.
    fn snippet(offers: Option<Offers>, name: &str) -> String {
        let offers = offers.expect("suggestions");
        let offer = offers.offers().iter().find(|offer| offer.name() == name);
        offer.expect("the suggestion").snippet().clone()
    }

    /// Each mistake with the letters it is under.
    fn flaws(language: &impl Language, text: &str) -> Vec<(String, String)> {
        let units: Vec<u16> = text.encode_utf16().collect();
        let told = |flaw: &Flaw| {
            let marked = &units[flaw.range().clone()];
            let says = flaw.says().trim_start_matches("formulaHelp.flaw.");
            (says.to_string(), String::from_utf16_lossy(marked))
        };
        language.flaws().iter().map(told).collect()
    }
}
