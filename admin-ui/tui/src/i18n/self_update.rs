//! The self-update command's words, kept apart from the rest of the client's.

use super::{
    auth::Auth, graph::Graph, lsp::Lsp, menu_bar::MenuBar, messages, storage::Storage, sync::Sync,
    Entry, Text,
};

/// The self-update command's words.
pub(super) struct SelfUpdate;

impl SelfUpdate {
    pub(super) fn entries() -> impl Iterator<Item = &'static (&'static str, Entry)> {
        messages::TUI
            .iter()
            .chain(SelfUpdate::messages().iter())
            .chain(Auth::messages().iter())
            .chain(Graph::messages())
            .chain(Lsp::messages())
            .chain(MenuBar::messages())
            .chain(Sync::messages())
            .chain(Storage::messages())
    }

    pub(super) fn messages() -> &'static [(&'static str, Entry)] {
        &[
            (
                "tui.help.cmd.selfUpdate",
                Entry {
                    en: Text::One("Replace this losos with a newer published release"),
                    sk: Text::One("Nahradiť tento losos novším zverejneným vydaním"),
                    de: Text::One(
                        "Dieses losos durch eine neuere veröffentlichte Version ersetzen",
                    ),
                },
            ),
            (
                "tui.help.opt.check",
                Entry {
                    en: Text::One("Check for a newer release without replacing the binary"),
                    sk: Text::One(
                        "Skontrolovať novšie vydanie bez nahradenia spustiteľného súboru",
                    ),
                    de: Text::One(
                        "Auf eine neuere Version prüfen, ohne die Binärdatei zu ersetzen",
                    ),
                },
            ),
            (
                "tui.help.opt.tag",
                Entry {
                    en: Text::One("Install a specific release tag or pre-release"),
                    sk: Text::One("Nainštalovať konkrétny tag vydania alebo predbežné vydanie"),
                    de: Text::One(
                        "Einen bestimmten Release-Tag oder eine Vorabversion installieren",
                    ),
                },
            ),
            (
                "tui.help.opt.force",
                Entry {
                    en: Text::One("Reinstall even if already on the same version"),
                    sk: Text::One("Preinštalovať aj keď už beží rovnaká verzia"),
                    de: Text::One(
                        "Auch dann neu installieren, wenn bereits dieselbe Version läuft",
                    ),
                },
            ),
        ]
    }
}
