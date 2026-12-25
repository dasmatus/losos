use super::*;
use alloc::vec;

#[test]
fn nix_string_lists_parse_and_refuse_bare_words() {
    assert_eq!(Literal::new("[ ]").string_list(), Some(vec![]));
    assert_eq!(Literal::new("[]").string_list(), Some(vec![]));
    assert_eq!(
        Literal::new("[ \"a\" \"b c\" ]").string_list(),
        Some(vec!["a".into(), "b c".into()])
    );
    assert_eq!(Literal::new("[\"a\"\"b\"]").string_list(), None);
    assert_eq!(Literal::new("[ a ]").string_list(), None);
    assert_eq!(Literal::new("[ \"a\" 1 ]").string_list(), None);
}

#[test]
fn a_literal_always_fits_its_editor() {
    let doc = sample();
    let cases: Vec<(&str, Value)> = vec![
        ("hostName", json!("box-2")),
        ("repos.enable", json!(false)),
        ("repos.site.defaultPrivate", json!("private")),
        ("storage.fillPercent", json!(80)),
        ("cluster.idleLoadThreshold", json!(1.0)),
        ("cluster.idleLoadThreshold", json!(0.25)),
        ("cache.substituters", json!(["https://a", "https://b"])),
        ("cache.substituters", json!([])),
        ("tls.certFile", json!(null)),
        ("tls.certFile", json!("/var/secrets/x")),
    ];
    for (name, value) in cases {
        let editor = &doc.find(name).unwrap().editor;
        let lit = editor
            .to_literal(&value)
            .unwrap_or_else(|| panic!("{name}: no literal"));
        assert_eq!(editor.fits(&lit), Ok(()), "{name}: {lit}");
    }
    assert_eq!(Literal::quote("a\"b\\c"), "\"a\\\"b\\\\c\"");
}
