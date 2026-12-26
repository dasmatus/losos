mod json;
mod nix;
mod shell;

use alloc::{string::String, vec::Vec};

use losos_editor_core::Language;

/// A text with `|` where the cursor stands.
struct Cursor;

impl Cursor {
    fn cut(marked: &str) -> (String, usize) {
        let at = marked.find('|').expect("a cursor");
        (
            marked.replacen('|', "", 1),
            marked[..at].encode_utf16().count(),
        )
    }

    /// The names offered, and the letters they replace.
    fn offered(language: &dyn Language, text: &str, at: usize) -> (Vec<String>, String) {
        let Some(offers) = language.offers(at) else {
            return (Vec::new(), String::new());
        };
        let names = offers.offers().iter().map(|offer| offer.name().clone());
        let units: Vec<u16> = text.encode_utf16().collect();
        let over = String::from_utf16(&units[offers.range().clone()]).expect("whole letters");
        (names.collect(), over)
    }

    /// Each mistake as its key and the letters under it.
    fn flaws(language: &dyn Language, text: &str) -> Vec<(String, String)> {
        let units: Vec<u16> = text.encode_utf16().collect();
        let found = language.flaws().into_iter();
        found
            .map(|flaw| {
                let under = String::from_utf16(&units[flaw.range().clone()]);
                (flaw.says().clone(), under.expect("whole letters"))
            })
            .collect()
    }
}
