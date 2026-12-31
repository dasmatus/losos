//! The words of `losos auth` and `--json`, kept apart from the rest.

use super::{Entry, Text};

/// The words of `losos auth` and `--json`.
pub(super) struct Auth;

impl Auth {
    pub(super) fn messages() -> &'static [(&'static str, Entry)] {
        &[
            (
                "tui.help.cmd.auth",
                Entry {
                    en: Text::One("Sign in and out, and see who is signed in"),
                    sk: Text::One("Prihlásenie, odhlásenie a kto je prihlásený"),
                    de: Text::One("An- und abmelden und sehen, wer angemeldet ist"),
                },
            ),
            (
                "tui.help.cmd.authStatus",
                Entry {
                    en: Text::One("Ask the box who is signed in on this computer"),
                    sk: Text::One("Spýtať sa zariadenia, kto je na tomto počítači prihlásený"),
                    de: Text::One("Die Box fragen, wer auf diesem Computer angemeldet ist"),
                },
            ),
            (
                "tui.help.cmd.authToken",
                Entry {
                    en: Text::One("Print the box's access token, for another program to use"),
                    sk: Text::One("Vypísať prístupový token zariadenia pre iný program"),
                    de: Text::One("Das Zugriffstoken der Box für ein anderes Programm ausgeben"),
                },
            ),
            (
                "tui.help.opt.json",
                Entry {
                    en: Text::One("Write one JSON object per line, for a program to read"),
                    sk: Text::One("Vypisovať jeden objekt JSON na riadok, pre iný program"),
                    de: Text::One("Ein JSON-Objekt pro Zeile ausgeben, für ein anderes Programm"),
                },
            ),
            (
                "tui.app.noStart",
                Entry {
                    en: Text::One("The app put losos at {path}, but it does not start there"),
                    sk: Text::One("Aplikácia uložila losos do {path}, ale nedá sa tam spustiť"),
                    de: Text::One(
                        "Die App hat losos unter {path} abgelegt, es startet dort aber nicht",
                    ),
                },
            ),
            (
                "tui.app.elsewhere",
                Entry {
                    en: Text::One("{url} asked to be approved at another address"),
                    sk: Text::One("{url} žiada schválenie na inej adrese"),
                    de: Text::One("{url} will die Freigabe unter einer anderen Adresse"),
                },
            ),
            (
                "tui.app.setUp",
                Entry {
                    en: Text::One("Set up this computer"),
                    sk: Text::One("Nastaviť tento počítač"),
                    de: Text::One("Diesen Computer einrichten"),
                },
            ),
            (
                "tui.app.terminal",
                Entry {
                    en: Text::One("Use the terminal client"),
                    sk: Text::One("Použiť terminálového klienta"),
                    de: Text::One("Terminal-Client verwenden"),
                },
            ),
            (
                "tui.app.minimize",
                Entry {
                    en: Text::One("Minimize"),
                    sk: Text::One("Minimalizovať"),
                    de: Text::One("Minimieren"),
                },
            ),
            (
                "tui.app.maximize",
                Entry {
                    en: Text::One("Maximize"),
                    sk: Text::One("Maximalizovať"),
                    de: Text::One("Maximieren"),
                },
            ),
            (
                "tui.app.close",
                Entry {
                    en: Text::One("Close"),
                    sk: Text::One("Zavrieť"),
                    de: Text::One("Schließen"),
                },
            ),
            (
                "tui.app.noTerminal",
                Entry {
                    en: Text::One("No terminal was found on this computer"),
                    sk: Text::One("Na tomto počítači sa nenašiel terminál"),
                    de: Text::One("Auf diesem Computer wurde kein Terminal gefunden"),
                },
            ),
        ]
    }
}
