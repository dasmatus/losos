//! Tests of `net`.

use super::*;

fn eps() -> Vec<String> {
    vec![
        "http://127.0.0.1:11434".to_string(),
        "unix:/run/losos-search/cloud.sock".to_string(),
    ]
}

#[test]
fn urls_are_held_to_the_endpoints() {
    assert_eq!(
        allow(&eps(), "http://127.0.0.1:11434/api/chat").unwrap(),
        Target {
            url: "http://127.0.0.1:11434/api/chat".to_string(),
            socket: None
        }
    );
    assert_eq!(
        allow(&eps(), "unix:/run/losos-search/cloud.sock/search?q=a").unwrap(),
        Target {
            url: "http://localhost/search?q=a".to_string(),
            socket: Some("/run/losos-search/cloud.sock".to_string())
        }
    );
    assert_eq!(
        allow(&eps(), "unix:/run/losos-search/cloud.sock")
            .unwrap()
            .url,
        "http://localhost/"
    );
    for bad in [
        "http://127.0.0.1:114340/x",
        "http://127.0.0.1:11434.evil.example/x",
        "http://127.0.0.1:8082/api/apply",
        "unix:/run/losos-search/cloud.sockX/y",
        "unix:/run/other.sock/",
        "https://example.org/",
        "http://127.0.0.1:11434/a b",
        "http://127.0.0.1:11434/a\r\nX: y",
    ] {
        assert!(matches!(allow(&eps(), bad), Err(Error::Denied(_))), "{bad}");
    }
    let any = vec!["https://*".to_string()];
    assert!(allow(&any, "https://artifacthub.io/api").is_ok());
    assert!(allow(&any, "http://artifacthub.io/api").is_err());
    assert!(allow(&any, "https://user@evil/").is_err());
}

#[test]
fn heads_are_parsed() {
    let (status, headers) =
        parse_head("HTTP/1.1 201 Created\r\nContent-Type: text/plain\r\nX-A:  b ").unwrap();
    assert_eq!(status, 201);
    assert_eq!(
        headers[0],
        ("content-type".to_string(), "text/plain".to_string())
    );
    assert_eq!(headers[1], ("x-a".to_string(), "b".to_string()));
    assert!(parse_head("garbage").is_none());
}
