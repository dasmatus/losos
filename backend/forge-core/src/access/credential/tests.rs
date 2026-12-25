use super::*;
use alloc::format;

fn basic(user: &str, password: &str) -> String {
    format!(
        "Basic {}",
        base64::engine::general_purpose::STANDARD.encode(format!("{user}:{password}"))
    )
}

#[test]
fn headers_parse_both_ways_git_and_tools_send_them() {
    assert_eq!(
        Credential::parse(&basic("notshared", "abc")),
        Some(Credential::Basic {
            user: "notshared".into(),
            password: "abc".into()
        })
    );
    assert_eq!(
        Credential::parse("token abc"),
        Some(Credential::Token("abc".into()))
    );
    assert_eq!(
        Credential::parse("Bearer abc"),
        Some(Credential::Token("abc".into()))
    );
    assert_eq!(Credential::parse("Digest x"), None);
    assert_eq!(Credential::parse("Basic !!!"), None);
}

#[test]
fn the_password_is_tried_before_the_user_name_and_empty_values_never() {
    let offered = |header: &str| {
        let found = Credential::parse(header).unwrap();
        found
            .candidates()
            .into_iter()
            .map(String::from)
            .collect::<Vec<_>>()
    };
    assert_eq!(offered(&basic("name", "abc")), ["abc", "name"]);
    assert_eq!(offered(&basic("abc", "")), ["abc"]);
    assert_eq!(offered("token abc"), ["abc"]);
}
