//! Narinfo text: the one unsigned line, rewritten; everything signed kept.

use alloc::string::String;

use crate::route::Route;

/// A narinfo as its publisher signed it.
#[derive(Clone, Copy, Debug)]
pub struct NarInfo<'text> {
    text: &'text str,
    nar_name: &'text str,
}

impl<'text> NarInfo<'text> {
    /// Reads a narinfo. None unless exactly one `URL:` line names one
    /// usable NAR file.
    #[must_use]
    pub fn parse(text: &'text str) -> Option<NarInfo<'text>> {
        let mut urls = text.lines().filter_map(|line| line.strip_prefix("URL: "));
        let url = urls.next()?;
        if urls.next().is_some() {
            return None;
        }
        let file = url.trim().rsplit('/').next()?;
        let nar_name = file.split(['?', '#']).next()?;
        Route::is_nar_name(nar_name).then_some(NarInfo { text, nar_name })
    }

    #[must_use]
    pub fn nar_name(&self) -> &'text str {
        self.nar_name
    }

    /// The same text with its `URL:` in this cache's layout.
    #[must_use]
    pub fn served_as(&self, hash: &str) -> String {
        let mut served = String::with_capacity(self.text.len() + hash.len());
        for line in self.text.lines() {
            if line.starts_with("URL: ") {
                served.extend(["URL: nar/", hash, "/", self.nar_name]);
            } else {
                served.push_str(line);
            }
            served.push('\n');
        }
        served
    }
}
