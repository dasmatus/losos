use super::*;
use serde_json::json;

/// A LosOS Login that answers introspection from a table, counting the
/// questions, to see the minute's memory at work.
#[test]
fn an_answer_is_kept_and_asked_again_once_it_runs_out() {
    use std::io::{BufRead, Read};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let asked = std::sync::Arc::new(Mutex::new(Vec::<String>::new()));
    let seen = asked.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut head = String::new();
            let mut length = 0;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    length = v.trim().parse().unwrap();
                }
                head.push_str(&line);
                if line == "\r\n" {
                    break;
                }
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            seen.lock()
                .unwrap()
                .push(format!("{head}{}", String::from_utf8(body).unwrap()));
            let exp = chrono::Utc::now().timestamp() + 3600;
            let answer = json!({
                "active": true, "client_id": "losos-companion",
                "exp": exp, "username": "matus",
            })
            .to_string();
            write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{answer}",
                    answer.len()
                )
                .unwrap();
        }
    });
    let mut c = Companion::new(addr, Some("s3cret".into()));
    let token = "authelia_at_abc.def";
    assert_eq!(*c.check(token, "mattbox.local").unwrap().person(), "matus");
    assert_eq!(*c.check(token, "mattbox.local").unwrap().person(), "matus");
    assert_eq!(asked.lock().unwrap().len(), 1, "the second call is kept");
    let first = asked.lock().unwrap()[0].clone();
    assert!(first.starts_with("POST /auth/api/oidc/introspection HTTP/1.1\r\n"));
    assert!(first.contains("X-Forwarded-Host: mattbox.local\r\n"));
    assert!(first.contains("X-Forwarded-Proto: https\r\n"));
    // lososd:s3cret
    assert!(first.contains("Authorization: Basic bG9zb3NkOnMzY3JldA==\r\n"));
    assert!(first.ends_with("token=authelia_at_abc.def&token_type_hint=access_token"));
    // Another address is another question: the token is bound to where
    // it was issued.
    c.check(token, "192.168.1.20").unwrap();
    assert_eq!(asked.lock().unwrap().len(), 2);
    // Run out the minute.
    let minute = Duration::from_secs(60);
    c.started = c.started.checked_sub(minute).unwrap();
    c.check(token, "mattbox.local").unwrap();
    assert_eq!(asked.lock().unwrap().len(), 3);
}

/// The box's own client ids and its own rule for names, not stand-ins.
#[test]
fn each_of_the_boxs_clients_is_told_apart() {
    let judge = |client: &str, person: &str| {
        let answer = json!({
            "active": true, "client_id": client, "exp": 2_000, "username": person,
        });
        Companion::judge(&answer, 1_500).map(|(grant, _)| grant.client())
    };
    assert_eq!(judge("losos-companion", "matus"), Some(Client::Companion));
    assert_eq!(judge("losos-backups", "matus"), Some(Client::Backups));
    assert_eq!(judge("losos-tui", "matus"), Some(Client::Tui));
    assert_eq!(judge("gitlab", "matus"), None);
    assert_eq!(judge("losos-tui", "Matus Smith"), None);
}
