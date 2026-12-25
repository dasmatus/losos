use super::PageName;

#[test]
fn a_name_reads_as_a_title() {
    assert_eq!(PageName::title("guides/Getting-started"), "Getting started");
}

#[test]
fn a_page_is_a_markdown_file_outside_hidden_folders() {
    assert_eq!(PageName::of_file("Home.md"), Some("Home"));
    assert_eq!(PageName::of_file("guides/Setup.MD"), Some("guides/Setup"));
    assert_eq!(PageName::of_file("Notes.markdown"), Some("Notes"));
    for other in ["logo.png", ".gitea/x.md", ".md", "guides/.md", "md", "..md"] {
        assert_eq!(PageName::of_file(other), None, "{other}");
    }
}

#[test]
fn frames_are_not_listed() {
    assert!(PageName::is_listed("Home"));
    assert!(!PageName::is_listed("_Sidebar"));
    assert!(!PageName::is_listed("guides/_Footer"));
}

#[test]
fn a_name_that_leaves_the_wiki_is_no_page() {
    assert_eq!(PageName::clean("/guides/Setup/").unwrap(), "guides/Setup");
    for bad in [
        "", "../x", "a/../b", ".hidden", "a//b", "-flag", "a\\b", "a\0b",
    ] {
        assert_eq!(PageName::clean(bad).unwrap_err().status(), 404, "{bad:?}");
    }
    assert!(PageName::clean(&"a".repeat(255)).is_ok());
    assert!(PageName::clean(&"a".repeat(256)).is_err());
}
