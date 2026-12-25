//! The keys of every sentence help is given with.

use alloc::{format, string::String, vec::Vec};

use crate::{json, nix, shell};

/// Their words are the web UI's, `src/i18n/code-help-settings.ts`.
#[derive(Debug, Clone, Copy)]
pub enum Keys {}

impl Keys {
    #[must_use]
    pub fn all() -> Vec<String> {
        let shell = shell::Word::all().map(shell::Word::key);
        let flaws = shell::Slip::all().into_iter().map(shell::Slip::key);
        let given = shell::Given::all().into_iter().map(shell::Given::key);
        let nix = nix::Slip::all().into_iter().map(|slip| slip.key().into());
        let values = nix::About::all()
            .into_iter()
            .map(|about| about.key().into());
        let json = json::Slip::all().into_iter().map(|slip| slip.key().into());
        let fits = ["between", "atLeast", "atMost", "float", "int", "oneOf"].into_iter();
        let fits = fits.map(|name| format!("advanced.fit.{name}"));
        let all = shell.chain(flaws).chain(given).chain(nix).chain(values);
        all.chain(json).chain(fits).collect()
    }
}
