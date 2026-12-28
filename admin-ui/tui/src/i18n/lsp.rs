//! What `losos --help` says of `losos lsp`.

use super::{Entry, Text};

/// The words around the language server.
pub(super) struct Lsp;

impl Lsp {
    pub(super) fn messages() -> &'static [(&'static str, Entry)] {
        &[(
            "tui.lsp.help",
            Entry {
                en: Text::One("Help an editor with widgets, apps, pages, TeX formulas, workflows, Compose files, cloud-init, settings, JSON, shell commands and password rules, as a language server on stdin and stdout"),
                sk: Text::One("Pomáhať editoru s widgetmi, aplikáciami, stránkami, vzorcami v TeXu, workflowmi, súbormi Compose, cloud-init, nastaveniami, JSON a príkazmi shellu a pravidlami pre heslá, ako jazykový server na stdin a stdout"),
                de: Text::One("Einem Editor bei Widgets, Apps, Seiten, TeX-Formeln, Workflows, Compose-Dateien, cloud-init, Einstellungen, JSON- und Shell-Befehlen und Passwortregeln helfen, als Sprachserver auf stdin und stdout"),
            },
        )]
    }
}
