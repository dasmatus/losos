use super::{FirmwareMenu, Row};

#[test]
fn the_menu_counts_down() {
    let rows = FirmwareMenu::rows("Secure Boot: enabled.", 27);
    assert!(rows
        .iter()
        .any(|row| matches!(row, Row::Muted(text) if text.contains("in 27 s"))));
}
