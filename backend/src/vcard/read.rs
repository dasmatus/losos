//! One line of a card read into a [`Contact`].

use super::{
    label_of, matrix_from_uri, split_escaped, unescape, Address, Contact, Labelled, Line, Name,
};

impl Contact {
    /// Take what `line` says into the contact; `labels` are the card's
    /// `X-ABLABEL`s by group.
    pub(super) fn read(&mut self, line: &Line, labels: &[(String, String)]) {
        match line.name.as_str() {
            "FN" => self.name = line.text(),
            "N" => self.read_name(line),
            "NICKNAME" => {
                if self.nickname.is_empty() {
                    self.nickname = split_escaped(&line.raw, ',')
                        .first()
                        .map(|nick| unescape(nick))
                        .unwrap_or_default();
                }
            }
            "ORG" => {
                if self.org.is_empty() {
                    self.org = line
                        .parts()
                        .iter()
                        .map(|part| part.trim())
                        .filter(|part| !part.is_empty())
                        .collect::<Vec<_>>()
                        .join(", ");
                }
            }
            "TITLE" => self.title = line.text(),
            "EMAIL" => self.emails.push(Labelled {
                value: line.text(),
                label: label_of(line, labels),
            }),
            "TEL" => self.phones.push(Labelled {
                value: line.text(),
                label: label_of(line, labels),
            }),
            "ADR" => self.read_address(line, labels),
            "CATEGORIES" => {
                for tag in split_escaped(&line.raw, ',') {
                    let tag = unescape(&tag);
                    if !tag.trim().is_empty() {
                        self.tags.push(tag);
                    }
                }
            }
            "URL" => {
                let value = line.text();
                if let Some(matrix) = matrix_from_uri(&value) {
                    self.matrix_once(matrix);
                } else {
                    self.urls.push(Labelled {
                        value,
                        label: label_of(line, labels),
                    });
                }
            }
            "IMPP" | "X-MATRIX" => {
                if let Some(matrix) = matrix_from_uri(&line.text()) {
                    self.matrix_once(matrix);
                }
            }
            "X-LOSOS-MESH" => self.mesh = line.text(),
            "BDAY" => self.birthday = line.text(),
            "NOTE" => {
                if self.note.is_empty() {
                    self.note = line.text();
                }
            }
            "UID" => self.uid = line.text(),
            _ => {}
        }
    }

    /// The first Matrix address a card gives is the one kept.
    fn matrix_once(&mut self, matrix: String) {
        if self.matrix.is_empty() {
            self.matrix = matrix;
        }
    }

    /// An `N` line: the name's five parts.
    fn read_name(&mut self, line: &Line) {
        let parts = line.parts();
        let at = |index: usize| {
            parts
                .get(index)
                .cloned()
                .unwrap_or_default()
                .replace(',', " ")
        };
        self.n = Name {
            family: at(0),
            given: at(1),
            additional: at(2),
            prefix: at(3),
            suffix: at(4),
        };
    }

    /// An `ADR` line: the street's two parts joined, then the rest.
    fn read_address(&mut self, line: &Line, labels: &[(String, String)]) {
        let parts = line.parts();
        let at = |index: usize| parts.get(index).cloned().unwrap_or_default();
        let street = [at(2), at(1)]
            .into_iter()
            .map(|part| part.trim().to_string())
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        self.addresses.push(Address {
            street,
            locality: at(3),
            region: at(4),
            code: at(5),
            country: at(6),
            label: label_of(line, labels),
        });
    }
}
