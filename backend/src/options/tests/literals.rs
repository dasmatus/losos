use super::*;

#[test]
fn nix_string_lists_parse_and_refuse_bare_words() {
    assert_eq!(nix_string_list("[ ]"), Some(vec![]));
    assert_eq!(nix_string_list("[]"), Some(vec![]));
    assert_eq!(
        nix_string_list("[ \"a\" \"b c\" ]"),
        Some(vec!["a".into(), "b c".into()])
    );
    assert_eq!(nix_string_list("[\"a\"\"b\"]"), None);
    assert_eq!(nix_string_list("[ a ]"), None);
    assert_eq!(nix_string_list("[ \"a\" 1 ]"), None);
}

#[test]
fn to_literal_is_the_inverse_of_fits() {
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
        let lit = to_literal(editor, &value).unwrap_or_else(|| panic!("{name}: no literal"));
        assert_eq!(fits(editor, &lit), Ok(()), "{name}: {lit}");
    }
    assert_eq!(quote("a\"b\\c"), "\"a\\\"b\\\\c\"");
}
