//! `GET /api/t3code/edge` through the real daemon, with a registrar that is
//! a TCP port with one canned answer. lososd asks over GraphQL first.

use super::*;

/// An edge that answers everything with `status` and `body`, and hands back
/// each request.
struct Registrar {
    url: String,
    asked: std::sync::mpsc::Receiver<String>,
}

impl Registrar {
    fn start(status: u16, body: &'static str) -> Registrar {
        let socket = TcpListener::bind(("127.0.0.1", HeldPort::new().number())).unwrap();
        let url = format!("http://{}", socket.local_addr().unwrap());
        let (seen, asked) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for stream in socket.incoming() {
                let mut stream = stream.unwrap();
                let mut text = String::new();
                let mut piece = [0u8; 4096];
                // The body is the last thing sent and ends with its brace.
                while !text.ends_with('}') {
                    let read = stream.read(&mut piece).unwrap();
                    if read == 0 {
                        break;
                    }
                    text.push_str(&String::from_utf8_lossy(&piece[..read]));
                }
                let length = body.len();
                let head = format!(
                    "HTTP/1.1 {status} X\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n"
                );
                let _ = stream.write_all(&[head.as_bytes(), body.as_bytes()].concat());
                let _ = seen.send(text);
            }
        });
        Registrar { url, asked }
    }

    /// A box with the option on whose edge is at `url`, and its token file.
    fn daemon(url: &str) -> (Daemon, TempDir) {
        let files = TempDir::new().unwrap();
        let token = files.path().join("token");
        std::fs::write(&token, "edge-secret\n").unwrap();
        let env = [
            ("LOSOS_T3CODE", "1"),
            ("LOSOS_APPLIANCE_ID", "den"),
            ("LOSOS_PROXY_TOKEN_FILE", token.to_str().unwrap()),
            ("LOSOS_REGISTRAR_URL", url),
        ];
        (Daemon::start_plugins(&[], &env), files)
    }
}

#[test]
fn the_edges_t3_code_is_asked_for_with_the_boxs_token() {
    let edge = Registrar::start(
        200,
        r#"{"data":{"t3code":{"hosted":true,"state":"waiting","code":"BGBW-THGW","box":{"load":42,"loadAgeSeconds":3,"sessions":2}}}}"#,
    );
    let (d, _files) = Registrar::daemon(&edge.url);
    let a = d.admin("GET", "/api/t3code/edge", &Value::Null);
    assert_eq!(a.status, 200, "{}", String::from_utf8_lossy(&a.body));
    let url = "https://accounts.t3.codes/device?user_code=BGBW-THGW";
    assert_eq!(
        a.json(),
        json!({"enabled": true, "hosted": true, "reason": null, "state": "waiting",
            "code": "BGBW-THGW", "url": url, "sessions": 2})
    );
    assert!(a.head.to_ascii_lowercase().contains("no-store"));
    let asked = edge.asked.recv_timeout(Duration::from_secs(30)).unwrap();
    assert!(asked.starts_with("POST /graphql HTTP/1.1"), "{asked}");
    let (_, body) = asked.split_once("\r\n\r\n").unwrap();
    let body: Value = serde_json::from_str(body).unwrap();
    assert!(body["query"].as_str().unwrap().contains("t3code"), "{body}");
    assert!(
        asked.contains("den") && asked.contains("edge-secret"),
        "{asked}"
    );
    // It shows a sign-in code: sections.json says admin.
    assert_eq!(d.person("ada", "GET", "/api/t3code/edge").status, 403);
    assert_eq!(d.person("root", "GET", "/api/t3code/edge").status, 200);
}

#[test]
fn an_edge_without_t3_code_or_away_is_an_ordinary_answer() {
    let edge = Registrar::start(404, "");
    let gone = "http://127.0.0.1:1".to_string();
    let cases = [
        (edge.url.as_str(), "notHosted"),
        (gone.as_str(), "noAnswer"),
        ("", "noEdge"),
    ];
    for (url, reason) in cases {
        let (d, _files) = Registrar::daemon(url);
        let a = d.admin("GET", "/api/t3code/edge", &Value::Null);
        assert_eq!((a.status, &a.json()["reason"]), (200, &json!(reason)));
        assert_eq!(a.json()["hosted"], false);
    }
}

#[test]
fn with_the_option_off_no_edge_is_asked() {
    let d = Daemon::start_plugins(&[], &[]);
    let a = d.admin("GET", "/api/t3code/edge", &Value::Null);
    let quiet = json!({"enabled": false, "hosted": false, "reason": null, "state": null,
        "code": null, "url": null, "sessions": 0});
    assert_eq!((a.status, a.json()), (200, quiet));
}
