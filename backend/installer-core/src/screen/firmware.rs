//! The firmware menu on the panel.

use super::Row;
use alloc::vec::Vec;
use alloc::{format, vec};

/// The menu that asks which firmware the installed system boots with.
pub struct FirmwareMenu;

impl FirmwareMenu {
    /// The menu, with the seconds left before it picks autodetect.
    #[must_use]
    pub fn rows(secure_boot: &str, seconds_left: u64) -> Vec<Row> {
        vec![
            Row::Head("Choose the firmware mode for the installed system".into()),
            Row::Muted(secure_boot.into()),
            Row::Gap,
            Row::Strong("1   BIOS".into()),
            Row::Strong("2   UEFI".into()),
            Row::Strong("3   Autodetect".into()),
            Row::Gap,
            Row::Muted(format!(
                "Press 1, 2 or 3. Autodetect starts in {seconds_left} s and uses the"
            )),
            Row::Muted("firmware that started this stick, which is the right choice".into()),
            Row::Muted("on almost every machine.".into()),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::{FirmwareMenu, Row};

    #[test]
    fn the_menu_counts_down() {
        let rows = FirmwareMenu::rows("Secure Boot: enabled.", 27);
        assert!(rows
            .iter()
            .any(|row| matches!(row, Row::Muted(text) if text.contains("in 27 s"))));
    }
}
