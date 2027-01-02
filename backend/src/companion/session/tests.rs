use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;

use losos_sign_in_core::token::Token;
use serde_json::json;

use crate::companion::Companion;

/// A LosOS Login that says `name` got as far as `level`, once per question,
/// and hands back what it was asked.
fn login(name: &'static str, level: u8) -> (Companion, std::sync::mpsc::Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let (tell, told) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let lines = BufReader::new(stream.try_clone().unwrap()).lines();
            let head: Vec<String> = lines
                .map(Result::unwrap)
                .take_while(|line| !line.is_empty())
                .collect();
            tell.send(head.join("\n")).unwrap();
            let data = json!({ "username": name, "authentication_level": level });
            let body = json!({ "status": "OK", "data": data }).to_string();
            let length = body.len();
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\
                 Content-Length: {length}\r\n\r\n{body}"
            )
            .unwrap();
        }
    });
    (Companion::new(address, None), told)
}

fn cookies() -> String {
    let token = Token::parse(&"a".repeat(43)).unwrap();
    format!("theme=dark; losos_session={}", token.expose())
}

#[test]
fn only_a_second_step_of_the_same_person_counts() {
    let (companion, told) = login("anna", 2);
    assert!(companion.signed_in_twice("anna", &cookies()));
    let asked = told.recv().unwrap();
    assert!(
        asked.starts_with("GET /auth/api/state HTTP/1.1\n"),
        "{asked}"
    );
    assert!(asked.contains("Cookie: losos_session=aaaa"), "{asked}");
    assert!(!asked.contains("theme"), "{asked}");
    assert!(!companion.signed_in_twice("bob", &cookies()));

    let (companion, _told) = login("anna", 1);
    assert!(!companion.signed_in_twice("anna", &cookies()));
}

#[test]
fn nobody_is_asked_about_without_a_session() {
    let (companion, told) = login("anna", 2);
    assert!(!companion.signed_in_twice("anna", "theme=dark"));
    assert!(told.try_recv().is_err());
}
