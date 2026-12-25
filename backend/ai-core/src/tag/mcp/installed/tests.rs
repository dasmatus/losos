use super::*;
use alloc::string::ToString;

#[test]
fn services_are_listed_without_their_settings() {
    let answer = Installed::view(
        r#"{"installed":[
                {"id":"one","kind":"service","name":"Notes\u0007 here","values":{"token":"secret-value"}},
                {"id":"two","kind":"mcp","name":"Hidden"}]}"#,
    );
    assert_eq!(answer["total"], 1);
    assert_eq!(answer["items"][0]["name"], "Notes here");
    assert_eq!(answer["items"][0]["source"], Value::Null);
    assert!(!answer.to_string().contains("secret-value"));
    let bare = Installed::view(r#"[{"kind":"service"}]"#);
    assert_eq!(bare["total"], 1);
    for broken in ["", "{", "7"] {
        assert_eq!(Installed::view(broken), json!({ "items": [], "total": 0 }));
    }
}
