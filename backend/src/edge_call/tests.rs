use std::path::Path;

use serde_json::{json, Value};

use super::fake_curl::{Called, FakeCurl};
use super::*;

struct Call;

impl Call {
    fn of(curl: &Path) -> EdgeCall<'_> {
        EdgeCall {
            curl,
            url: "https://register.example/",
            who: Who {
                appliance_id: "mattbox",
                token: "secret-token",
            },
            schemes: Schemes::Https,
            pin: Some("cGlu"),
            timeout_secs: 25,
            max_reply: 1000,
        }
    }

    fn order(curl: &FakeCurl) -> anyhow::Result<(u16, String)> {
        let body = json!({ "listing_id": "lst_1", "quantity": 4 });
        let (status, said) =
            Call::of(&curl.path()).run("POST", "/market/listings/close", Some(body))?;
        Ok((status, String::from_utf8(said)?))
    }

    fn told(text: &str, flag: &str, value: &str) -> bool {
        text.contains(&format!("\n{flag}\n{value}\n"))
    }
}

#[test]
fn a_new_edge_answers_in_graphql_and_the_route_is_not_asked() {
    let done = r#"{"data":{"marketListingClose":true}}"#;
    let curl = FakeCurl::new().answers(Called::Graph, 200, done);
    assert_eq!(Call::order(&curl).unwrap(), (204, String::new()));
    assert_eq!(curl.times(Called::Graph), 1);
    assert_eq!(curl.times(Called::Route), 0);
    let given = curl.given(Called::Graph);
    let who = json!({ "appliance_id": "mattbox", "token": "secret-token" });
    assert_eq!(given["extensions"], who);
    assert_eq!(given["variables"]["input"]["listing_id"], "lst_1");
}

#[test]
fn an_old_edge_gets_the_old_route_with_the_old_body() {
    for status in [404, 405, 415, 400] {
        let curl = FakeCurl::new().answers(Called::Graph, status, "").answers(
            Called::Route,
            201,
            r#"{"order_id":"ord_1"}"#,
        );
        let answer = Call::order(&curl).unwrap();
        assert_eq!(answer, (201, r#"{"order_id":"ord_1"}"#.to_string()));
        assert_eq!(curl.times(Called::Route), 1);
        let old = json!({
            "listing_id": "lst_1", "quantity": 4,
            "appliance_id": "mattbox", "token": "secret-token",
        });
        assert_eq!(curl.given(Called::Route), old);
        let told = curl.told(Called::Route);
        assert!(told.ends_with("https://register.example/market/listings/close\n"));
    }
}

#[test]
fn a_request_that_may_have_run_is_not_sent_again() {
    let route = || FakeCurl::new().answers(Called::Route, 200, "{}");
    let silent = route();
    let why = Call::order(&silent).unwrap_err().to_string();
    assert_eq!(why, "the edge did not answer: Operation timed out");
    assert_eq!(silent.times(Called::Route), 0);

    let long = route().answers(Called::Graph, 200, &"a".repeat(1251));
    assert!(Call::order(&long).is_err());
    assert_eq!(long.times(Called::Route), 0);

    for status in [401, 413, 429, 500, 502, 503, 504] {
        let curl = route().answers(Called::Graph, status, "no");
        assert_eq!(Call::order(&curl).unwrap(), (status, "no".to_string()));
        assert_eq!(curl.times(Called::Route), 0);
    }
    let odd = route().answers(Called::Graph, 200, "<html>");
    assert_eq!(Call::order(&odd).unwrap().0, 502);
    assert_eq!(odd.times(Called::Route), 0);
}

#[test]
fn a_refusal_keeps_its_status_and_its_words() {
    let refuse = |message: &str, more: Value| {
        let mut extensions = more;
        extensions["status"] = json!(409);
        let error = json!({ "message": message, "extensions": extensions });
        let said = json!({ "data": null, "errors": [error] }).to_string();
        Call::order(&FakeCurl::new().answers(Called::Graph, 200, &said)).unwrap()
    };
    assert_eq!(refuse("sold out", json!({})), (409, "sold out".to_string()));
    assert_eq!(refuse("HTTP 409", json!({})), (409, String::new()));
    let (_, coded) = refuse("fees", json!({ "code": "owed" }));
    let coded: Value = serde_json::from_str(&coded).unwrap();
    assert_eq!(coded, json!({ "code": "owed", "error": "fees" }));
}

#[test]
fn curl_is_held_to_https_the_pin_a_time_and_a_size_and_never_told_the_token() {
    let curl = FakeCurl::new()
        .answers(Called::Graph, 404, "")
        .answers(Called::Route, 204, "");
    Call::order(&curl).unwrap();
    for (called, size) in [(Called::Graph, "1250"), (Called::Route, "1000")] {
        let told = curl.told(called);
        assert!(!told.contains("secret-token"), "{told}");
        assert!(!told.contains("--location") && !told.contains("--insecure"));
        for (flag, value) in [
            ("--proto", "=https"),
            ("--proto-redir", "=https"),
            ("--max-redirs", "0"),
            ("--pinnedpubkey", "sha256//cGlu"),
            ("--max-time", "25"),
            ("--max-filesize", size),
            ("--data-binary", "@-"),
            ("--request", "POST"),
        ] {
            assert!(Call::told(&told, flag, value), "{flag} {value}: {told}");
        }
    }
}

// The whole list, because curl can send a request again by itself: neither
// call may be told `--retry` or anything like it.
#[test]
fn curl_is_told_these_arguments_and_never_to_retry() {
    let curl = FakeCurl::new()
        .answers(Called::Graph, 404, "")
        .answers(Called::Route, 204, "");
    Call::order(&curl).unwrap();
    for (called, size, path) in [
        (Called::Graph, "1250", "graphql"),
        (Called::Route, "1000", "market/listings/close"),
    ] {
        let url = format!("https://register.example/{path}");
        let list = [
            "--silent",
            "--show-error",
            "--max-redirs\n0",
            "--proto\n=https",
            "--proto-redir\n=https",
            "--max-time\n25",
            "--max-filesize",
            size,
            "--header\nAccept: application/json",
            "--write-out\n\n%{http_code}",
            "--request\nPOST",
            "--pinnedpubkey\nsha256//cGlu",
            "--header\nContent-Type: application/json",
            "--data-binary\n@-",
            url.as_str(),
        ];
        assert_eq!(curl.told(called), list.join("\n") + "\n");
        assert_eq!(curl.times(called), 1);
    }
}

#[test]
fn a_kept_route_is_called_directly() {
    let curl = FakeCurl::new().answers(Called::Route, 200, "{}");
    let path = curl.path();
    let call = Call::of(&path);
    call.run("POST", "/market/llm/chat", Some(json!({})))
        .unwrap();
    assert_eq!(curl.times(Called::Graph), 0);
    assert_eq!(curl.times(Called::Route), 1);
}

#[tokio::test]
async fn dropping_the_async_call_stops_curl() {
    let curl = FakeCurl::new();
    let done = curl.holding("done", "");
    std::fs::remove_file(&done).unwrap();
    let slow = curl.slow(&done);
    let call = Call::of(&slow);
    let asked = call.run_async("POST", "/calls/guest-link", Some(json!({})));
    let waited = tokio::time::timeout(std::time::Duration::from_millis(300), asked).await;
    assert!(waited.is_err());
    tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
    assert!(!done.exists(), "curl ran on");
}
