use super::*;

fn public() -> IpAddr {
    "1.1.1.1".parse().unwrap()
}

#[test]
fn a_call_goes_to_the_address_that_was_checked() {
    let call = Call::to("https://social.example/users/zoe", false).unwrap();
    assert_eq!(call.server(), ("social.example", 443));
    let lan: IpAddr = "10.0.0.1".parse().unwrap();
    assert_eq!(call.pick([lan, public()].into_iter()), Ok(public()));
    let args = call.fetch(public(), 0);
    let expected = [
        "--silent",
        "--show-error",
        "--fail",
        "--max-time",
        "1",
        "--max-filesize",
        "262144",
        "--proto",
        "=https",
        "--max-redirs",
        "0",
        "--resolve",
        "social.example:443:1.1.1.1",
        "--header",
        "Accept: application/activity+json, application/ld+json; profile=\"https://www.w3.org/ns/activitystreams\"",
        "--header",
        "User-Agent: LosOS",
        "--",
        "https://social.example/users/zoe",
    ];
    assert_eq!(args, expected);
}

#[test]
fn an_ipv6_server_keeps_its_brackets_for_curl() {
    let call = Call::to("http://[fd00::1]:81/x", true).unwrap();
    assert_eq!(call.server(), ("fd00::1", 81));
    let ip = call.pick(["fd00::1".parse().unwrap()].into_iter()).unwrap();
    let args = call.fetch(ip, 5);
    assert_eq!(args[8], "=https,http");
    assert_eq!(args[12], "[fd00::1]:81:[fd00::1]");
}

#[test]
fn a_posted_header_stays_one_line_and_curl_writes_host() {
    let call = Call::to("https://social.example/inbox", false).unwrap();
    let headers = [
        ("host".to_string(), "social.example".to_string()),
        ("date".to_string(), "now\r\nX: y".to_string()),
    ];
    let args = call.post(public(), 20, &headers);
    assert_eq!(args[13..15], ["--header", "date: nowX: y"]);
    assert_eq!(
        args[args.len() - 4..],
        ["--data-binary", "@-", "--", "https://social.example/inbox"]
    );
}

#[test]
fn an_answer_is_a_small_json_document() {
    let call = Call::to("https://a.example/", false).unwrap();
    let text = |result: Result<Value>| result.unwrap_err().to_string();
    assert_eq!(
        call.document(true, b"{}", b"").unwrap(),
        serde_json::json!({})
    );
    assert_eq!(
        text(call.document(false, b"", b"curl: (22) 404\n")),
        "https://a.example/ did not answer: curl: (22) 404"
    );
    assert_eq!(
        text(call.document(true, &vec![b' '; 256 * 1024 + 1], b"")),
        "https://a.example/ sent too much"
    );
    assert_eq!(
        text(call.document(true, b"<html>", b"")),
        "https://a.example/ sent no JSON"
    );
    assert_eq!(call.taken(true, b""), Ok(()));
    assert_eq!(
        call.taken(false, b"no\n").unwrap_err().to_string(),
        "https://a.example/: no"
    );
    assert_eq!(call.unresolved().to_string(), "a.example does not resolve");
}
