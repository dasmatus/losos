//! What the Storage pane says beyond the web UI's own words.

use super::{Entry, Text};

/// The Storage pane's words.
pub(super) struct Storage;

impl Storage {
    pub(super) fn messages() -> &'static [(&'static str, Entry)] {
        &[(
            "tui.edit.hintDisk",
            Entry {
                en: Text::One("Enter erases the disk and adds it right away. Esc cancels."),
                sk: Text::One("Enter disk hneď vymaže a pridá. Esc zruší."),
                de: Text::One("Enter löscht die Platte und fügt sie sofort hinzu. Esc bricht ab."),
            },
        )]
    }
}
