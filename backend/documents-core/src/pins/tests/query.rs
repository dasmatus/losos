//! What a page may ask for.

use alloc::string::ToString;

use crate::pins::{Asked, PinLimit};

#[test]
fn a_search_text_is_trimmed_one_line_and_short() {
    assert_eq!(Asked::query(None), Ok(None));
    assert_eq!(Asked::query(Some("  ")), Ok(None));
    assert_eq!(Asked::query(Some(" tax ")), Ok(Some("tax".to_string())));
    let most = "ž".repeat(PinLimit::QueryChars.size());
    assert!(Asked::query(Some(&most)).is_ok());
    let why = Asked::query(Some(&(most + "x"))).unwrap_err();
    assert_eq!(
        why.to_string(),
        "Search for 100 characters at most, on one line."
    );
    assert!(Asked::query(Some("a\nb")).is_err());
}

#[test]
fn a_path_starts_at_the_top_and_never_climbs() {
    assert_eq!(Asked::path("/"), Ok(()));
    assert_eq!(Asked::path("/My Files/ü"), Ok(()));
    let why = Asked::path("/../x").unwrap_err();
    assert_eq!(why.to_string(), "That is not a folder in LosOS Cloud.");
}
