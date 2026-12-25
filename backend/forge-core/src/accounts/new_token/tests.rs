use super::*;

#[test]
fn a_token_needs_a_name_and_then_a_scope() {
    let asked = |name: &str, scopes: &[&str]| NewToken {
        name: name.into(),
        scopes: scopes.iter().copied().map(String::from).collect(),
        replace: false,
    };
    let laptop = asked(" laptop ", &["write:issue", "all"]);
    let (name, scopes) = laptop.checked().unwrap();
    assert_eq!(
        (name, scopes.join(" ")),
        ("laptop", "all write:issue".into())
    );
    for name in ["  ", "two\nlines", &"n".repeat(101)] {
        let refused = asked(name, &["sudo"]).checked().unwrap_err();
        assert_eq!(refused.status(), 422);
        assert!(refused.message().starts_with("A token needs a name"));
    }
    let refused = asked("laptop", &["sudo"]).checked().unwrap_err();
    assert_eq!(*refused.message(), "\"sudo\" is not a scope");
}

#[test]
fn a_token_of_the_same_name_is_replaced_only_when_asked() {
    let read = |text: &str| serde_json::from_str::<NewToken>(text).unwrap();
    assert!(!read(r#"{"name":"laptop","scopes":["all"]}"#).replace);
    assert!(read(r#"{"name":"laptop","scopes":["all"],"replace":true}"#).replace);
}
