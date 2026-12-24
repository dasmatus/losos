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
        let w = Words(lang);
        let v = match self {
            Template::Flowchart => Template::flowchart(&w),
            Template::Architecture => Template::architecture(&w),
            Template::Mindmap => Template::mindmap(&w),
            Template::Board => Template::board(&w),
            Template::Network => Template::network(&w),
        };
        Parsed::from_value(v).unwrap_or(Parsed {
            nodes: Vec::new(),
            edges: Vec::new(),
            extra: serde_json::Map::new(),
        })
    }

    fn flowchart(w: &Words) -> serde_json::Value {
        json!({
            "nodes": [
                Piece::card("start", (0, 0, 220, 60), w.pick(("Start", "Začiatok", "Start"))).shaped("pill", Some("4")).0,
                Piece::card("ask", (0, 120, 220, 70), w.pick(("Gather the request", "Zozbierajte požiadavku", "Anfrage aufnehmen"))).0,
                Piece::card("clear", (0, 260, 220, 120), w.pick(("Is it clear?", "Je to jasné?", "Ist es klar?"))).shaped("diamond", Some("3")).0,
                Piece::card("work", (0, 450, 220, 70), w.pick(("Do the work", "Urobte prácu", "Arbeit erledigen"))).0,
                Piece::card("done", (0, 580, 220, 60), w.pick(("Done", "Hotovo", "Fertig"))).shaped("pill", Some("4")).0,
                Piece::card("question", (320, 285, 220, 70), w.pick(("Ask a question", "Opýtajte sa", "Nachfragen"))).0,
            ],
            "edges": [
                Piece::edge("e1", ("start", "bottom"), ("ask", "top")).0,
                Piece::edge("e2", ("ask", "bottom"), ("clear", "top")).0,
                Piece::edge("e3", ("clear", "bottom"), ("work", "top")).labelled(w.pick(("Yes", "Áno", "Ja"))).0,
                Piece::edge("e4", ("work", "bottom"), ("done", "top")).0,
                Piece::edge("e5", ("clear", "right"), ("question", "left")).labelled(w.pick(("No", "Nie", "Nein"))).0,
                Piece::edge("e6", ("question", "top"), ("ask", "right")).square().0,
            ],
        })
    }

    fn architecture(w: &Words) -> serde_json::Value {
        json!({
            "nodes": [
                Piece::group("services", (300, -40, 620, 380), w.pick(("Services", "Služby", "Dienste"))).0,
                Piece::card("people", (0, 120, 200, 70), w.pick(("People", "Ľudia", "Menschen"))).shaped("circle", Some("5")).0,
                Piece::card("web", (340, 20, 240, 80), w.pick(("**Web app**\nWhat people open", "**Webová aplikácia**\nTo, čo ľudia otvárajú", "**Web-App**\nDas, was man öffnet"))).0,
                Piece::card("api", (340, 200, 240, 80), w.pick(("**API**\nAnswers the web app", "**API**\nOdpovedá webovej aplikácii", "**API**\nAntwortet der Web-App"))).0,
                Piece::card("worker", (640, 200, 240, 80), w.pick(("**Worker**\nLong jobs, one at a time", "**Worker**\nDlhé úlohy, jedna po druhej", "**Worker**\nLange Aufgaben, eine nach der anderen"))).0,
                Piece::card("db", (340, 420, 240, 110), w.pick(("Database", "Databáza", "Datenbank"))).shaped("database", Some("6")).0,
                Piece::card("queue", (640, 420, 240, 110), w.pick(("Queue", "Fronta", "Warteschlange"))).shaped("database", Some("2")).0,
            ],
            "edges": [
                Piece::edge("a1", ("people", "right"), ("web", "left")).0,
                Piece::edge("a2", ("web", "bottom"), ("api", "top")).0,
                Piece::edge("a3", ("api", "bottom"), ("db", "top")).0,
                Piece::edge("a4", ("api", "right"), ("worker", "left")).0,
                Piece::edge("a5", ("worker", "bottom"), ("queue", "top")).0,
            ],
        })
    }

    fn network(w: &Words) -> serde_json::Value {
        json!({
            "nodes": [
                Piece::device("inet", (360, 0), "internet", w.pick(("Internet", "Internet", "Internet"))).0,
                Piece::device("router", (360, 180), "router", w.pick(("Home router", "Domáci router", "Heimrouter"))).0,
                Piece::device("box", (160, 360), "box", "mattbox").0,
                Piece::device("laptop", (560, 360), "laptop", w.pick(("Laptop", "Notebook", "Laptop"))).0,
                Piece::card("note", (-200, 120, 260, 120), w.pick((
                    "## Home network\nOne LosOS box behind the router.",
                    "## Domáca sieť\nJeden box LosOS za routerom.",
                    "## Heimnetz\nEine LosOS-Box hinter dem Router.",
                ))).colored("5").0,
            ],
            "edges": [
                Piece::cable("n1", "router", "inet").0,
                Piece::cable("n2", "router", "box").0,
                Piece::cable("n3", "router", "laptop").0,
            ],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Template;
    use crate::model::{Edge, Node};
    use alloc::vec::Vec;

    #[test]
    fn every_template_reads_in_every_language() {
        for t in Template::all() {
            for lang in ["en", "sk", "de"] {
                let doc = t.doc(lang);
                let nodes: Vec<Node> = doc.nodes.iter().filter_map(Node::read).collect();
                assert!(!nodes.is_empty(), "{t:?} {lang}");
                assert_eq!(
                    nodes.len(),
                    doc.nodes.len(),
                    "{t:?} {lang}: a card does not read"
                );
                for e in &doc.edges {
                    let e = Edge::read(e).expect("an arrow");
                    assert!(nodes.iter().any(|n| n.id == e.from_node), "{t:?}");
                    assert!(nodes.iter().any(|n| n.id == e.to_node), "{t:?}");
                }
            }
        }
        assert!(Template::parse("nope").is_none());
    }
}
