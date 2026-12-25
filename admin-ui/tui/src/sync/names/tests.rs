use super::*;

#[test]
fn a_name_never_leads_out_of_the_folder() {
    for name in ["", ".", "..", "a/b", "a\\b", "a\0b", ".losos-part-1"] {
        assert!(!Name::fits(name), "{name:?}");
    }
    assert!(Name::fits("správa č. 1.txt"));
}

#[test]
fn windows_has_names_of_its_own() {
    for name in ["nul", "COM1.txt", "a:b", "a?", "end.", "end "] {
        assert!(!Name::fits_windows(name), "{name:?}");
    }
    assert!(Name::fits_windows("console.txt") && Name::fits_windows("com.txt"));
    assert!(Name::fits_windows("čo10") && Name::fits_windows("letter"));
}

#[test]
fn a_second_copy_keeps_its_folder_and_its_ending() {
    let second = |path| Name::second(path, "think/pad", "2026-12-22 16.30");
    assert_eq!(
        second("a/b.tar.gz"),
        "a/b.tar (thinkpad 2026-12-22 16.30).gz"
    );
    assert_eq!(second(".profile"), ".profile (thinkpad 2026-12-22 16.30)");
}
