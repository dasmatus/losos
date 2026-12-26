//! What `losos --help` says of `losos lsp`.

use super::{Entry, Text};

/// The words around the language server.
pub(super) struct Lsp;

impl Lsp {
    pub(super) fn messages() -> &'static [(&'static str, Entry)] {
        &[(
            "tui.lsp.help",
            Entry {
                en: Text::One("Help an editor with widgets, apps, pages and password rules, as a language server on stdin and stdout"),
                sk: Text::One("Pomáhať editoru s widgetmi, aplikáciami, stránkami a pravidlami pre heslá, ako jazykový server na stdin a stdout"),
                de: Text::One("Einem Editor bei Widgets, Apps, Seiten und Passwortregeln helfen, als Sprachserver auf stdin und stdout"),
            },
        )]
    }
}
