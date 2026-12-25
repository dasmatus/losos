use super::EdgeKey;

#[test]
fn an_address_that_could_end_a_string_is_refused() {
    assert_eq!(
        EdgeKey::address(" https://register.example/ ").unwrap(),
        "https://register.example"
    );
    for bad in [
        "register.example",
        "https://",
        "https://r.example/\"x",
        "https://r.example/${x}",
        "https://r.example/#x",
    ] {
        assert!(EdgeKey::address(bad).is_err(), "{bad}");
    }
}

#[test]
fn an_answer_names_a_box_and_its_key() {
    let key =
        EdgeKey::parse(r#"{"id":"0123456789abcdef0123456789abcdef","thumbprint":"abc"}"#).unwrap();
    assert_eq!(
        key.server("https://r.example"),
        "https://r.example/tang/0123456789abcdef0123456789abcdef#abc"
    );
    for bad in [
        r#"{"id":"../../x","thumbprint":"abc"}"#,
        r#"{"id":"0123456789ABCDEF0123456789abcdef","thumbprint":"abc"}"#,
        r#"{"id":"0123456789abcdef0123456789abcdef"}"#,
        "not json",
    ] {
        assert!(EdgeKey::parse(bad).is_err(), "{bad}");
    }
}
