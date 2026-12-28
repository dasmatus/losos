//! Templates: small canvas fragments the page drops onto the canvas, in
//! English, Slovak or German. A template is an ordinary fragment, so it
//! goes in through the same door as a paste. The pieces they are built of
//! are in `pieces.rs`, the bigger layouts in `layouts.rs`.

use crate::file::Parsed;
use crate::pieces::{Piece, Words};
use alloc::vec::Vec;
use serde_json::json;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Template {
    Flowchart,
    Architecture,
    Mindmap,
    Board,
    Network,
}

impl Template {
    pub(crate) fn all() -> [Template; 5] {
        [
            Template::Flowchart,
            Template::Architecture,
            Template::Mindmap,
            Template::Board,
            Template::Network,
        ]
    }

    pub(crate) fn key(self) -> &'static str {
        match self {
            Template::Flowchart => "flowchart",
            Template::Architecture => "architecture",
            Template::Mindmap => "mindmap",
            Template::Board => "board",
            Template::Network => "network",
        }
    }

    pub(crate) fn parse(key: &str) -> Option<Template> {
        Template::all().into_iter().find(|t| t.key() == key)
    }

    pub(crate) fn doc(self, lang: &str) -> Parsed {
        let w = Words::new(lang);
        let v = match self {
            Template::Flowchart => Template::flowchart(&w),
            Template::Architecture => Template::architecture(&w),
            Template::Mindmap => Template::mindmap(&w),
            Template::Board => Template::board(&w),
            Template::Network => Template::network(&w),
        };
        Parsed::from_value(v).unwrap_or(
            Parsed::build()
                .nodes(Vec::new())
                .edges(Vec::new())
                .extra(serde_json::Map::new())
                .done(),
        )
    }

    fn flowchart(w: &Words) -> serde_json::Value {
        json!({
            "nodes": [
                Piece::card("start", (0, 0, 220, 60), w.pick(("Start", "Začiatok", "Start"))).shaped("pill", Some("4")).value(),
                Piece::card("ask", (0, 120, 220, 70), w.pick(("Gather the request", "Zozbierajte požiadavku", "Anfrage aufnehmen"))).value(),
                Piece::card("clear", (0, 260, 220, 120), w.pick(("Is it clear?", "Je to jasné?", "Ist es klar?"))).shaped("diamond", Some("3")).value(),
                Piece::card("work", (0, 450, 220, 70), w.pick(("Do the work", "Urobte prácu", "Arbeit erledigen"))).value(),
                Piece::card("done", (0, 580, 220, 60), w.pick(("Done", "Hotovo", "Fertig"))).shaped("pill", Some("4")).value(),
                Piece::card("question", (320, 285, 220, 70), w.pick(("Ask a question", "Opýtajte sa", "Nachfragen"))).value(),
            ],
            "edges": [
                Piece::edge("e1", ("start", "bottom"), ("ask", "top")).value(),
                Piece::edge("e2", ("ask", "bottom"), ("clear", "top")).value(),
                Piece::edge("e3", ("clear", "bottom"), ("work", "top")).labelled(w.pick(("Yes", "Áno", "Ja"))).value(),
                Piece::edge("e4", ("work", "bottom"), ("done", "top")).value(),
                Piece::edge("e5", ("clear", "right"), ("question", "left")).labelled(w.pick(("No", "Nie", "Nein"))).value(),
                Piece::edge("e6", ("question", "top"), ("ask", "right")).square().value(),
            ],
        })
    }

    fn architecture(w: &Words) -> serde_json::Value {
        json!({
            "nodes": [
                Piece::group("services", (300, -40, 620, 380), w.pick(("Services", "Služby", "Dienste"))).value(),
                Piece::card("people", (0, 120, 200, 70), w.pick(("People", "Ľudia", "Menschen"))).shaped("circle", Some("5")).value(),
                Piece::card("web", (340, 20, 240, 80), w.pick(("**Web app**\nWhat people open", "**Webová aplikácia**\nTo, čo ľudia otvárajú", "**Web-App**\nDas, was man öffnet"))).value(),
                Piece::card("api", (340, 200, 240, 80), w.pick(("**API**\nAnswers the web app", "**API**\nOdpovedá webovej aplikácii", "**API**\nAntwortet der Web-App"))).value(),
                Piece::card("worker", (640, 200, 240, 80), w.pick(("**Worker**\nLong jobs, one at a time", "**Worker**\nDlhé úlohy, jedna po druhej", "**Worker**\nLange Aufgaben, eine nach der anderen"))).value(),
                Piece::card("db", (340, 420, 240, 110), w.pick(("Database", "Databáza", "Datenbank"))).shaped("database", Some("6")).value(),
                Piece::card("queue", (640, 420, 240, 110), w.pick(("Queue", "Fronta", "Warteschlange"))).shaped("database", Some("2")).value(),
            ],
            "edges": [
                Piece::edge("a1", ("people", "right"), ("web", "left")).value(),
                Piece::edge("a2", ("web", "bottom"), ("api", "top")).value(),
                Piece::edge("a3", ("api", "bottom"), ("db", "top")).value(),
                Piece::edge("a4", ("api", "right"), ("worker", "left")).value(),
                Piece::edge("a5", ("worker", "bottom"), ("queue", "top")).value(),
            ],
        })
    }

    fn network(w: &Words) -> serde_json::Value {
        json!({
            "nodes": [
                Piece::device("inet", (360, 0), "internet", w.pick(("Internet", "Internet", "Internet"))).value(),
                Piece::device("router", (360, 180), "router", w.pick(("Home router", "Domáci router", "Heimrouter"))).value(),
                Piece::device("box", (160, 360), "box", "mattbox").value(),
                Piece::device("laptop", (560, 360), "laptop", w.pick(("Laptop", "Notebook", "Laptop"))).value(),
                Piece::card("note", (-200, 120, 260, 120), w.pick((
                    "## Home network\nOne LosOS box behind the router.",
                    "## Domáca sieť\nJeden box LosOS za routerom.",
                    "## Heimnetz\nEine LosOS-Box hinter dem Router.",
                ))).colored("5").value(),
            ],
            "edges": [
                Piece::cable("n1", "router", "inet").value(),
                Piece::cable("n2", "router", "box").value(),
                Piece::cable("n3", "router", "laptop").value(),
            ],
        })
    }
}

#[cfg(test)]
mod tests;
