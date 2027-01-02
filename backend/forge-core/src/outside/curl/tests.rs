use super::Curl;
use crate::import::{Address, Site, Source};
use crate::outside::{Answer, Ask};
use alloc::format;
use alloc::string::String;

#[test]
fn an_address_is_never_an_option() {
    let ask = Ask::Picture {
        url: "https://example.org/a.png".into(),
    };
    let arguments = Curl::arguments(&ask);
    let end = &arguments[arguments.len() - 2..];
    assert_eq!(end, ["--", "https://example.org/a.png"]);
    assert!(arguments
        .windows(2)
        .any(|two| two == ["--proto-redir", "=http,https"]));
}

#[test]
fn what_curl_wrote() {
    let wrote = |body: &str| format!("{body}{}200", Curl::mark());
    let read = |code, out: &str, err: &str| -> Answer { Curl::answer(code, out.as_bytes(), err) };
    let fine = read(0, &wrote("bytes"), "");
    assert_eq!(
        (fine.status(), fine.body().as_slice()),
        (200, &b"bytes"[..])
    );
    let refused = read(6, "", "curl: (6) Could not resolve host: nowhere");
    assert_eq!(refused.status(), 0);
    assert!(refused.error().contains("Could not resolve"));
    assert_eq!(read(0, "no mark", "").body(), &alloc::vec::Vec::<u8>::new());
    let long: String = "e".repeat(900);
    assert!(read(1, "", &long).error().len() < 300);
}

#[test]
fn the_token_is_no_argument() {
    let token = "ghp_0123456789abcdefghij";
    let source = Source::new(Site::Github, &Address::parse("a/b").unwrap());
    let ask = Ask::Page {
        source,
        path: "/repos/a/b".into(),
        token: Some(token.into()),
    };
    let arguments = Curl::arguments(&ask);
    assert!(arguments.iter().all(|one| !one.contains(token)));
    assert!(arguments
        .windows(2)
        .any(|two| two == ["--proto-redir", "=https"]));
    assert_eq!(
        arguments.last().map(String::as_str),
        Some("https://api.github.com/repos/a/b")
    );
    assert_eq!(
        Curl::settings(&ask),
        format!("oauth2-bearer = \"{token}\"\n")
    );
}
