use super::{Asked, Exchange, Nobody};
use alloc::string::ToString;
use serde_json::{json, Value};

#[test]
fn a_call_is_written_out_with_its_token_and_body() {
    let body = json!({ "a": 1 });
    let sent = Exchange::call("127.0.0.1:8008", ("PUT", "/x"), "tok", Some(&body));
    assert_eq!(
        sent.unwrap(),
        "PUT /x HTTP/1.0\r\nHost: 127.0.0.1:8008\r\nAccept: application/json\r\n\
         Content-Length: 7\r\nAuthorization: Bearer tok\r\n\
         Content-Type: application/json\r\n\r\n{\"a\":1}"
    );
    let bare = Exchange::call("h", ("GET", "/x"), "", None).unwrap();
    assert!(bare.ends_with("Content-Length: 0\r\n\r\n"));
    for (path, token) in [("/x y", ""), ("/x\r\nEvil: 1", ""), ("/x", "tok\n")] {
        assert!(Exchange::call("h", ("GET", path), token, None).is_err());
    }
}

#[test]
fn an_answer_is_taken_apart() {
    let raw = b"HTTP/1.0 200 OK\r\nX-One:  yes \r\n\r\n{\"b\":2}";
    let reply = Exchange::read(200, raw).unwrap().into_reply();
    assert_eq!(reply.header("x-one"), Some("yes"));
    assert_eq!(*reply.body(), json!({ "b": 2 }));
    let odd = Exchange::read(200, b"HTTP/1.0 200 OK\r\n\r\n<html>").unwrap();
    assert_eq!(*odd.into_reply().body(), Value::Null);
    assert!(Exchange::read(200, b"HTTP/1.0 200 OK\r\n").is_none());
}

#[test]
fn losos_login_s_answer_names_the_person_and_their_groups() {
    let raw = b"HTTP/1.0 200 OK\r\nRemote-User: eva\r\nRemote-Groups: a, ,b\r\n\r\n";
    let named = Exchange::read(200, raw).unwrap().person().unwrap();
    assert_eq!(
        named,
        ("eva".to_string(), ["a", "b"].map(Into::into).into())
    );
    let away = Exchange::read(401, raw).unwrap().person();
    assert_eq!(away, Err(Nobody::TurnedAway(401)));
    let unnamed = Exchange::read(200, b"HTTP/1.0 200 OK\r\nRemote-User:\r\n\r\n");
    assert_eq!(unnamed.unwrap().person(), Err(Nobody::Unnamed(200)));
}

#[test]
fn a_question_that_could_break_out_of_its_headers_is_not_asked() {
    let mut asked = Asked::build()
        .cookie(Some("losos_session=abc".into()))
        .original_url("https://mattbox.local/x".into())
        .original_method("GET".into())
        .forwarded_for("192.168.1.2".into())
        .done();
    let question = Exchange::question("127.0.0.1:9091", &asked).unwrap();
    assert!(question.contains("\r\nCookie: losos_session=abc\r\n"));
    assert!(question.ends_with("X-Forwarded-For: 192.168.1.2\r\n\r\n"));
    asked.original_url_mut().push_str("\r\nRemote-User: matus");
    assert!(Exchange::question("127.0.0.1:9091", &asked).is_none());
}
