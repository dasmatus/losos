use super::*;

fn token(open: &str) -> Option<String> {
    Asked {
        view: StoreView::Sharing,
        install: None,
        remove: None,
        share: false,
        open: Some(open.to_string()),
        again: false,
        origin: String::new(),
    }
    .token()
}

#[test]
fn a_token_is_read_out_of_what_was_pasted() {
    assert_eq!(token(" abc-1 ").as_deref(), Some("abc-1"));
    assert_eq!(
        token("https://box.local/api/store/share/abc-1?x=1").as_deref(),
        Some("abc-1")
    );
    assert_eq!(token("/share/abc.2/").as_deref(), Some("abc.2"));
    assert_eq!(token("not a token"), None);
    assert_eq!(token(""), None);
}
