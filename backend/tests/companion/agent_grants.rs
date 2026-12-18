//! What a person grants their AI tools: reads by default, writes and super
//! duper secure messaging when granted, a destructive call only confirmed
//! by its tool's name, and administrator rights only when granted too.

use super::*;

impl Daemon {
    /// Keep `grants` for Ada, as `POST /api/agents/grants` would.
    fn grant(&self, grants: &Value) {
        let file = self.dir.path().join("state").join("agent-grants.json");
        std::fs::write(file, json!({ "ada": grants }).to_string()).unwrap();
    }

    /// `method path` as the companion, with `confirm` in `X-Losos-Confirm`.
    fn confirmed(&self, method: &str, path: &str, confirm: &str, body: &str) -> (u16, Value) {
        let request = format!(
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nX-Forwarded-Host: mattbox.local\r\n\
             Connection: close\r\nAuthorization: Bearer {ADA}\r\nX-Losos-Confirm: {confirm}\r\n\
             Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        let mut socket = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        socket.write_all(request.as_bytes()).unwrap();
        let mut raw = String::new();
        socket.read_to_string(&mut raw).unwrap();
        let status = raw.split_whitespace().nth(1).unwrap().parse().unwrap();
        let body = raw.split_once("\r\n\r\n").map_or("", |(_, b)| b);
        (
            status,
            serde_json::from_str(body).unwrap_or(Value::String(body.into())),
        )
    }
}

/// Whether an answer is the agents' gate refusing, rather than the route.
fn gate(answer: &(u16, Value)) -> bool {
    answer.0 == 403 && answer.1["agents"] == true
}

#[test]
fn an_ai_tool_writes_only_what_its_person_granted() {
    let (addr, _) = login();
    let d = Daemon::start(&addr, true);
    let look = r#"{"blur": "strangers"}"#;

    // Nothing granted: reads pass, writes and secure messaging do not.
    assert_eq!(d.call("GET", "/api/settings", Some(ADA)).0, 200);
    let answer = d.send("POST", "/api/pictures", Some(ADA), look);
    assert!(gate(&answer), "{answer:?}");
    assert!(answer.1["error"].as_str().unwrap().contains("only read"));
    assert!(gate(&d.call(
        "GET",
        "/api/chat/super-duper-secure",
        Some(ADA)
    )));
    // Its own grants are out of its reach.
    assert!(gate(&d.send(
        "POST",
        "/api/agents/grants",
        Some(ADA),
        r#"{"write":true}"#
    )));

    d.grant(&json!({ "write": true }));
    let answer = d.send("POST", "/api/pictures", Some(ADA), look);
    assert!(!gate(&answer), "{answer:?}");
    // A destructive call wants its own name, not another's.
    let answer = d.send(
        "DELETE",
        "/api/tag/asks/aaaaaaaaaaaaaaaaaaaaaaaa",
        Some(ADA),
        "",
    );
    assert!(
        answer.1["error"]
            .as_str()
            .unwrap()
            .contains("ask the person"),
        "{answer:?}"
    );
    assert!(gate(&d.confirmed(
        "DELETE",
        "/api/tag/asks/aaaaaaaaaaaaaaaaaaaaaaaa",
        "factory_reset",
        ""
    )));
    let answer = d.confirmed(
        "DELETE",
        "/api/tag/asks/aaaaaaaaaaaaaaaaaaaaaaaa",
        "tag_ask_stop",
        "",
    );
    assert!(!gate(&answer), "{answer:?}");
    // An administrator's AI tools are no administrator without the grant.
    let answer = d.call("GET", "/api/people", Some(ADA));
    assert_eq!(answer.0, 403, "{answer:?}");
    let tools = d.call("GET", "/api/agents/tools", Some(ADA)).1;
    let names: Vec<_> = tools["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| &t["name"])
        .collect();
    assert!(
        names.contains(&&json!("pictures_settings_set")),
        "{names:?}"
    );
    assert!(!names.contains(&&json!("people_list")), "{names:?}");
    assert!(!names.contains(&&json!("sdsmm_chats")), "{names:?}");

    d.grant(&json!({ "write": true, "admin": true, "secure": true }));
    assert_eq!(d.call("GET", "/api/people", Some(ADA)).0, 200);
    assert_eq!(d.call("GET", "/api/me", Some(ADA)).1["admin"], true);
    assert!(!gate(&d.call(
        "GET",
        "/api/chat/super-duper-secure",
        Some(ADA)
    )));
}
