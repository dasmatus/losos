//! The pieces templates are built of, and the two templates laid out by
//! loops (the mind map and the board).

use crate::templates::Template;
use alloc::{format, vec, vec::Vec};
use serde_json::{json, Value};

/// The words for one language out of an (en, sk, de) triple.
#[derive(losos_fields::Fields)]
#[fields(names(lang), new)]
pub(crate) struct Words<'a>(&'a str);

impl Words<'_> {
    pub(crate) fn pick(&self, t: (&'static str, &'static str, &'static str)) -> &'static str {
        match self.0 {
            "sk" => t.1,
            "de" => t.2,
            _ => t.0,
        }
    }
}

/// A card or an arrow of a template, as JSON.
#[derive(losos_fields::Fields)]
#[fields(names(value), get)]
pub(crate) struct Piece(Value);

impl Piece {
    /// `r`: x, y, width, height.
    pub(crate) fn card(id: &str, r: (i64, i64, i64, i64), text: &str) -> Piece {
        Piece(
            json!({ "id": id, "type": "text", "x": r.0, "y": r.1, "width": r.2, "height": r.3, "text": text }),
        )
    }

    pub(crate) fn group(id: &str, r: (i64, i64, i64, i64), label: &str) -> Piece {
        Piece(
            json!({ "id": id, "type": "group", "x": r.0, "y": r.1, "width": r.2, "height": r.3, "label": label }),
        )
    }

    /// A device card centred on `c`: its name, and its kind in `losos.device`.
    pub(crate) fn device(id: &str, c: (i64, i64), kind: &str, name: &str) -> Piece {
        Piece(json!({
            "id": id, "type": "text", "x": c.0 - 88, "y": c.1 - 36, "width": 176, "height": 72,
            "text": name,
            "losos": { "device": { "type": kind } },
        }))
    }

    /// `from` and `to`: a card and the side the arrow meets it on.
    pub(crate) fn edge(id: &str, from: (&str, &str), to: (&str, &str)) -> Piece {
        Piece(
            json!({ "id": id, "fromNode": from.0, "fromSide": from.1, "toNode": to.0, "toSide": to.1 }),
        )
    }

    /// A line with no arrowhead, between two devices.
    pub(crate) fn cable(id: &str, from: &str, to: &str) -> Piece {
        Piece(json!({ "id": id, "fromNode": from, "toNode": to, "toEnd": "none" }))
    }

    pub(crate) fn shaped(mut self, shape: &str, color: Option<&str>) -> Piece {
        self.0["styleAttributes"] = json!({ "shape": shape });
        if let Some(c) = color {
            self.0["color"] = c.into();
        }
        self
    }

    pub(crate) fn colored(mut self, color: &str) -> Piece {
        self.0["color"] = color.into();
        self
    }

    pub(crate) fn labelled(mut self, label: &str) -> Piece {
        self.0["label"] = label.into();
        self
    }

    pub(crate) fn square(mut self) -> Piece {
        self.0["styleAttributes"] = json!({ "pathfindingMethod": "square" });
        self
    }
}

impl Template {
    pub(crate) fn mindmap(w: &Words) -> Value {
        let branches = [
            (("Goals", "Ciele", "Ziele"), "1", (-380, -220)),
            (("People", "Ľudia", "Menschen"), "2", (160, -260)),
            (("Timeline", "Časový plán", "Zeitplan"), "3", (420, -40)),
            (("Risks", "Riziká", "Risiken"), "4", (220, 200)),
            (("Budget", "Rozpočet", "Budget"), "5", (-300, 220)),
            (
                ("Open questions", "Otvorené otázky", "Offene Fragen"),
                "6",
                (-520, 0),
            ),
        ];
        let idea = w.pick(("# Main idea", "# Hlavná myšlienka", "# Hauptidee"));
        let mut nodes = vec![
            Piece::card("idea", (-120, -40, 240, 80), idea)
                .shaped("pill", None)
                .0,
        ];
        let mut edges = Vec::new();
        for (i, (words, color, at)) in branches.iter().enumerate() {
            let id = format!("b{i}");
            nodes.push(
                Piece::card(&id, (at.0, at.1, 200, 60), w.pick(*words))
                    .colored(color)
                    .0,
            );
            let mut e =
                json!({ "id": format!("m{i}"), "fromNode": "idea", "toNode": id, "toEnd": "none" });
            e["color"] = (*color).into();
            edges.push(e);
        }
        json!({ "nodes": nodes, "edges": edges })
    }

    pub(crate) fn board(w: &Words) -> Value {
        let cols = [
            (
                ("To do", "Na urobenie", "Zu tun"),
                [
                    ("Write the plan", "Napísať plán", "Plan schreiben"),
                    (
                        "Ask Anna about the room",
                        "Opýtať sa Anny na miestnosť",
                        "Anna nach dem Raum fragen",
                    ),
                ],
            ),
            (
                ("Doing", "Robí sa", "In Arbeit"),
                [
                    ("Draft the slides", "Pripraviť snímky", "Folien entwerfen"),
                    ("Book the train", "Kúpiť lístok na vlak", "Zug buchen"),
                ],
            ),
            (
                ("Done", "Hotovo", "Erledigt"),
                [
                    ("Pick a date", "Vybrať dátum", "Datum festlegen"),
                    ("Send the invite", "Poslať pozvánku", "Einladung senden"),
                ],
            ),
        ];
        let mut nodes = Vec::new();
        let mut x = 0;
        for (i, (title, cards)) in cols.iter().enumerate() {
            nodes.push(Piece::group(&format!("col{i}"), (x, 0, 260, 360), w.pick(*title)).0);
            let mut y = 40;
            for (j, c) in cards.iter().enumerate() {
                let text = format!("- [{}] {}", if i == 2 { "x" } else { " " }, w.pick(*c));
                nodes.push(Piece::card(&format!("c{i}{j}"), (x + 20, y, 220, 90), &text).0);
                y += 110;
            }
            x += 300;
        }
        json!({ "nodes": nodes, "edges": [] })
    }
}
