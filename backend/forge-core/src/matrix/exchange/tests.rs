use super::*;
use serde_json::json;

#[test]
fn query_values_are_encoded() {
    assert_eq!(Exchange::encode("a b/c+d"), "a%20b%2Fc%2Bd");
    assert_eq!(Exchange::encode("abc-_.~"), "abc-_.~");
}

#[test]
fn a_url_says_where_to_connect_and_what_to_ask() {
    let to = Exchange::parse("https://box.local/.well-known/x?a=1").unwrap();
    assert_eq!((to.tls, to.host, to.port), (true, "box.local", 443));
    assert_eq!(
        to.request(),
        "GET /.well-known/x?a=1 HTTP/1.0\r\nHost: box.local\r\n\
             Accept: application/json\r\nUser-Agent: LosOS Repos\r\n\r\n"
    );
    let to = Exchange::parse("http://127.0.0.1:8448").unwrap();
    assert_eq!((to.tls, to.port, to.path), (false, 8448, "/"));
    assert_eq!(to.authority, "127.0.0.1:8448");
    assert_eq!(Exchange::parse("ftp://box.local/"), None);
    assert_eq!(Exchange::parse("https://box.local:x/"), None);
}

#[test]
fn an_answer_is_a_status_and_json() {
    let read = |raw: &str| Exchange::answer(raw.as_bytes());
    assert_eq!(
        read("HTTP/1.1 200 OK\r\nA: b\r\n\r\n{\"sub\":\"x\"}\n"),
        Some((200, json!({"sub": "x"})))
    );
    assert_eq!(
        read("HTTP/1.1 404 No\r\n\r\n<html>"),
        Some((404, Value::Null))
    );
    assert_eq!(read("garbage"), None);
    assert_eq!(read("HTTP/1.1 ok\r\n\r\n{}"), None);
}
