//! The unlock menu: the ways this machine can take, the key for each, and
//! what the panel and the text console show while it counts down. The
//! numbers are the same on every machine: the edge, offered only by a stick
//! made for one, is the last. Every way but the keyfile seals the key to the
//! TPM2 chip, so a machine without one gets no menu.

use super::Mode;
use crate::screen::Row;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::{format, vec};

/// The menu's entries in the order they are numbered. `None` is the
/// installer's own pick. A Tang server is not among them: `--tang` or a
/// medium's preset names one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choices {
    entries: Vec<Option<Mode>>,
    edge: bool,
}

/// What a key or a typed line chose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Automatic: the installer decides, as it does with no answer.
    Automatic,
    /// One way, fixed.
    Way(Mode),
}

impl Choices {
    /// The menu for this machine. `chip` says a TPM2 is visible, `edge`
    /// that the medium names an edge and the install is not edgeless.
    /// None without a chip: the keyfile is then the only way.
    #[must_use]
    pub fn offered(chip: bool, edge: bool) -> Option<Choices> {
        if !chip {
            return None;
        }
        // The edge comes last, so the other numbers never move.
        let mut entries = vec![None, Some(Mode::Tpm), Some(Mode::Keyfile)];
        if edge {
            entries.push(Some(Mode::TangEdge));
        }
        Some(Choices { entries, edge })
    }

    /// The keys that answer, `1` up to the number of entries.
    #[must_use]
    pub fn keys(&self) -> String {
        (1..=self.entries.len())
            .map(|number| number.to_string())
            .collect()
    }

    /// The entry a key or a typed line names, if any.
    #[must_use]
    pub fn pick(&self, typed: &str) -> Option<Answer> {
        let number: usize = typed.trim().parse().ok()?;
        let entry = self.entries.get(number.checked_sub(1)?)?;
        Some(entry.map_or(Answer::Automatic, Answer::Way))
    }

    /// The panel while the menu waits, with the seconds left.
    #[must_use]
    pub fn rows(&self, seconds_left: u64) -> Vec<Row> {
        let mut rows = vec![
            Row::Head("Choose how the disk opens when the box starts".into()),
            Row::Gap,
        ];
        rows.extend(self.lines().into_iter().map(Row::Strong));
        rows.push(Row::Gap);
        rows.push(Row::Muted(format!(
            "Press 1 to {}. Automatic starts in {seconds_left} s and uses",
            self.entries.len()
        )));
        rows.push(Row::Muted(self.automatic().into()));
        rows
    }

    /// One line per entry, `1   Automatic` and so on.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        self.entries
            .iter()
            .enumerate()
            .map(|(index, entry)| format!("{}   {}", index + 1, Answer::of(*entry).label()))
            .collect()
    }

    /// What Automatic does on this machine, in a few words.
    #[must_use]
    pub fn automatic(&self) -> &'static str {
        if self.edge {
            "the TPM chip, and the edge too when it answers."
        } else {
            "the TPM chip."
        }
    }
}

impl Answer {
    fn of(entry: Option<Mode>) -> Answer {
        entry.map_or(Answer::Automatic, Answer::Way)
    }

    /// The entry's name on the menu.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Answer::Automatic => "Automatic",
            Answer::Way(Mode::Tpm) => "The TPM chip",
            Answer::Way(Mode::TangEdge) => "The TPM chip and the edge",
            Answer::Way(Mode::Tang) => "The TPM chip and a Tang server",
            Answer::Way(Mode::Keyfile) => "A key on the boot partition (no protection)",
        }
    }
}

#[cfg(test)]
mod tests;
