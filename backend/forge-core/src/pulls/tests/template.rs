use super::super::Template;

#[test]
fn a_template_is_found_in_any_letter_case() {
    for name in ["pull_request_template.md", "PULL_REQUEST_TEMPLATE.md"] {
        assert!(Template::is_named(name), "{name}");
    }
    assert!(!Template::is_named("PULL_REQUEST_TEMPLATE"));
    assert_eq!(Template::folders()[0], ".github");
}

#[test]
fn an_empty_template_is_none() {
    assert_eq!(Template::read(b" \r\n"), None);
    assert_eq!(Template::read(b"## What\r\n").as_deref(), Some("## What\n"));
}
