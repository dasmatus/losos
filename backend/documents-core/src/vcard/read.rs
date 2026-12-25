//! One line of a card read into a [`Contact`].

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::labels::Labels;
use super::line::Line;
use super::{Address, Contact, Labelled, Name};

impl Contact {
    /// Take what `line` says into the contact; `labels` are the card's
    /// `X-ABLABEL`s by group.
    pub(super) fn read(&mut self, line: &Line, labels: &Labels) {
        match line.name().as_str() {
            "FN" => self.set_name(line.text()),
            "N" => self.read_name(line),
            "NICKNAME" => {
                if self.nickname().is_empty() {
                    self.set_nickname(line.parts(',').swap_remove(0));
                }
            }
            "ORG" => {
                if self.org().is_empty() {
                    self.set_org(
                        line.parts(';')
                            .iter()
                            .map(|part| part.trim())
                            .filter(|part| !part.is_empty())
                            .collect::<Vec<_>>()
                            .join(", "),
                    );
                }
            }
            "TITLE" => self.set_title(line.text()),
            "EMAIL" => self
                .emails_mut()
                .push(Labelled::new(line.text(), labels.label(line))),
            "TEL" => self
                .phones_mut()
                .push(Labelled::new(line.text(), labels.label(line))),
            "ADR" => self.read_address(line, labels),
            "CATEGORIES" => {
                for tag in line.parts(',') {
                    if !tag.trim().is_empty() {
                        self.tags_mut().push(tag);
                    }
                }
            }
            "URL" => {
                let value = line.text();
                if let Some(matrix) = Contact::matrix_from_uri(&value) {
                    self.matrix_once(matrix);
                } else {
                    self.urls_mut()
                        .push(Labelled::new(value, labels.label(line)));
                }
            }
            "IMPP" | "X-MATRIX" => {
                if let Some(matrix) = Contact::matrix_from_uri(&line.text()) {
                    self.matrix_once(matrix);
                }
            }
            "X-LOSOS-MESH" => self.set_mesh(line.text()),
            "BDAY" => self.set_birthday(line.text()),
            "NOTE" => {
                if self.note().is_empty() {
                    self.set_note(line.text());
                }
            }
            "UID" => self.set_uid(line.text()),
            _ => {}
        }
    }

    /// The first Matrix address a card gives is the one kept.
    fn matrix_once(&mut self, matrix: String) {
        if self.matrix().is_empty() {
            self.set_matrix(matrix);
        }
    }

    /// An `N` line: the name's five parts.
    fn read_name(&mut self, line: &Line) {
        let parts = line.parts(';');
        let at = |index: usize| {
            parts
                .get(index)
                .cloned()
                .unwrap_or_default()
                .replace(',', " ")
        };
        self.set_n(
            Name::build()
                .family(at(0))
                .given(at(1))
                .additional(at(2))
                .prefix(at(3))
                .suffix(at(4))
                .done(),
        );
    }

    /// An `ADR` line: the street's two parts joined, then the rest.
    fn read_address(&mut self, line: &Line, labels: &Labels) {
        let parts = line.parts(';');
        let at = |index: usize| parts.get(index).cloned().unwrap_or_default();
        let street = [at(2), at(1)]
            .into_iter()
            .map(|part| part.trim().to_string())
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        self.addresses_mut().push(
            Address::build()
                .street(street)
                .locality(at(3))
                .region(at(4))
                .code(at(5))
                .country(at(6))
                .label(labels.label(line))
                .done(),
        );
    }
}
