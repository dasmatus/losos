use super::PageText;

#[test]
fn a_cut_page_says_so() {
    assert_eq!(PageText::shown(b"Water", 5), "Water");
    assert_eq!(PageText::shown(b"Water", 9), "Water\n\n…");
    assert_eq!(PageText::shown(b"a\xff", 2), "a\u{fffd}");
}

#[test]
fn a_page_is_a_megabyte_at_most() {
    let most = "a".repeat(PageText::most_bytes());
    assert!(PageText::check(&most).is_ok());
    let refused = PageText::check(&(most + "a")).unwrap_err();
    assert_eq!(refused.status(), 422);
    assert_eq!(*refused.message(), "The page is longer than a megabyte.");
}

#[test]
fn a_kept_page_ends_its_last_line() {
    assert_eq!(PageText::kept("a\r\nb"), "a\nb\n");
    assert_eq!(PageText::kept("a\n"), "a\n");
    assert_eq!(PageText::kept(""), "\n");
}
