//! What `losos graph` says, and any question a box is too old for.

use super::{Entry, Text};

/// The words around a box's GraphQL API.
pub(super) struct Graph;

impl Graph {
    pub(super) fn messages() -> &'static [(&'static str, Entry)] {
        &[
            (
                "tui.graph.tooOld",
                Entry {
                    en: Text::One("This box is older than this losos. It will answer after its next update."),
                    sk: Text::One("Toto zariadenie je staršie než tento losos. Odpovie po ďalšej aktualizácii."),
                    de: Text::One("Diese Box ist älter als dieses losos. Nach ihrem nächsten Update antwortet sie."),
                },
            ),
            (
                "tui.graph.help",
                Entry {
                    en: Text::One("Ask a box a GraphQL question; prints the data as JSON"),
                    sk: Text::One("Položiť zariadeniu otázku v GraphQL; vypíše údaje v JSON"),
                    de: Text::One("Einer Box eine GraphQL-Frage stellen; gibt die Daten als JSON aus"),
                },
            ),
            (
                "tui.graph.argDocument",
                Entry {
                    en: Text::One("The GraphQL document, or - to read it from stdin"),
                    sk: Text::One("Dokument GraphQL, alebo -, ak sa má čítať zo stdin"),
                    de: Text::One("Das GraphQL-Dokument, oder -, um es von stdin zu lesen"),
                },
            ),
            (
                "tui.graph.argVariables",
                Entry {
                    en: Text::One("The document's variables as a JSON object"),
                    sk: Text::One("Premenné dokumentu ako objekt JSON"),
                    de: Text::One("Die Variablen des Dokuments als JSON-Objekt"),
                },
            ),
            (
                "tui.graph.badVariables",
                Entry {
                    en: Text::One("The variables are not a JSON object."),
                    sk: Text::One("Premenné nie sú objekt JSON."),
                    de: Text::One("Die Variablen sind kein JSON-Objekt."),
                },
            ),
            (
                "tui.graph.notBox",
                Entry {
                    en: Text::One("{url} is an edge. `losos graph` asks a box; `losos call` calls an edge."),
                    sk: Text::One("{url} je edge. `losos graph` sa pýta zariadenia, na edge slúži `losos call`."),
                    de: Text::One("{url} ist eine Edge. `losos graph` fragt eine Box; eine Edge ruft `losos call` auf."),
                },
            ),
        ]
    }
}
