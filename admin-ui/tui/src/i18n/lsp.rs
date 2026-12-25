//! What `losos --help` says of `losos lsp`.

use super::{Entry, Text};

/// The words around the language server.
pub(super) struct Lsp;

impl Lsp {
    pub(super) fn messages() -> &'static [(&'static str, Entry)] {
        &[(
            "tui.lsp.help",
            Entry {
                en: Text::One("Help an editor with a box's password rules, as a language server on stdin and stdout"),
                sk: Text::One("Pomáhať editoru s pravidlami pre heslá, ako jazykový server na stdin a stdout"),
                de: Text::One("Einem Editor bei den Passwortregeln einer Box helfen, als Sprachserver auf stdin und stdout"),
            },
        )]
    }
}
