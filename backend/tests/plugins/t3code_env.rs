//! The T3 Code environment through the real daemon: `/api/t3code/*` asks
//! the edge's GraphQL with a registrar that is a TCP port with canned answers.

use super::*;

struct Registrar {
    url: String,
    asked: std::sync::mpsc::Receiver<String>,
}

impl Registrar {
    fn start<F>(status: u16, answer: F) -> Registrar
    where
        F: Fn(&str) -> String + Send + 'static,
    {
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
                let body = answer(&text);
                let head = format!(
                    "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(&[head.as_bytes(), body.as_bytes()].concat());
                let _ = seen.send(text);
            }
        });
        Registrar { url, asked }
    }

    fn daemon(&self, enabled: bool) -> (Daemon, TempDir) {
        let files = TempDir::new().unwrap();
        let token = files.path().join("token");
        std::fs::write(&token, "edge-secret\n").unwrap();
        let people = files.path().join("users.yml");
        let users = json!({"users": {
            "ada": {"displayname": "Ada", "password": "x", "groups": ["losos-look"]},
            "gus": {"displayname": "Gus", "password": "x", "groups": ["losos-guests"]}
        }});
        std::fs::write(&people, users.to_string()).unwrap();
        let mut env = vec![
            ("LOSOS_APPLIANCE_ID", "den"),
            ("LOSOS_PROXY_TOKEN_FILE", token.to_str().unwrap()),
            ("LOSOS_REGISTRAR_URL", self.url.as_str()),
            ("LOSOS_PEOPLE_FILE", people.to_str().unwrap()),
            ("LOSOS_PEOPLE_DIR", files.path().to_str().unwrap()),
        ];
        if enabled {
            env.push(("LOSOS_T3CODE", "1"));
        }
        (Daemon::start_plugins(&[], &env), files)
    }
}

fn fixed(status: u16, body: &'static str) -> Registrar {
    Registrar::start(status, move |_| body.to_string())
}

fn expect(a: &Answer, status: u16, path: &str) {
    assert_eq!(a.status, status, "{path}: {:?}", a.body);
}

fn graph_answer(request: &str) -> String {
    let (_, raw) = request.split_once("\r\n\r\n").unwrap();
    let sent: Value = serde_json::from_str(raw).unwrap();
    let op = sent["variables"]["input"]["ask"]["op"].as_str().unwrap();
    let answer = match op {
        "exec" => json!({"op": "exec", "exit_code": 0, "signal": null, "stdout": "hi\n",
            "stderr": "", "timed_out": false, "truncated": false}),
        "read_file" => json!({"op": "read_file", "content": "hi", "size": 2, "offset": 1,
            "truncated": false}),
        "write_file" => json!({"op": "write_file", "bytes": 2}),
        "list_dir" => json!({"op": "list_dir", "entries": [{"name": "a", "kind": "file",
            "size": 2}], "truncated": false}),
        other => panic!("unexpected op {other}"),
    };
    json!({"data": {"t3codeEnv": {"box": "den", "answer": answer}}}).to_string()
}

fn expected(op: &str) -> Value {
    match op {
        "exec" => json!({"box": "den", "exitCode": 0, "signal": null, "stdout": "hi\n",
            "stderr": "", "timedOut": false, "truncated": false}),
        "read_file" => json!({"box": "den", "content": "hi", "size": 2, "offset": 1,
            "truncated": false}),
        "write_file" => json!({"box": "den", "bytes": 2}),
        _ => json!({"box": "den", "entries": [{"name": "a", "kind": "file", "size": 2}],
            "truncated": false}),
    }
}

fn check_asked(reg: &Registrar, op: &str) {
    let asked = reg.asked.recv_timeout(Duration::from_secs(30)).unwrap();
    assert!(asked.starts_with("POST /graphql HTTP/1.1"), "{asked}");
    let (_, raw) = asked.split_once("\r\n\r\n").unwrap();
    let sent: Value = serde_json::from_str(raw).unwrap();
    assert!(sent["query"].as_str().unwrap().contains("t3codeEnv"));
    assert_eq!(sent["variables"]["input"]["ask"]["op"], op, "{sent}");
    assert_eq!(sent["extensions"]["appliance_id"], "den");
    assert_eq!(sent["extensions"]["token"], "edge-secret");
}

#[test]
fn signed_in_members_run_all_four_operations_through_graphql() {
    let reg = Registrar::start(200, graph_answer);
    let (d, _files) = reg.daemon(true);
    for op in ["exec", "read_file", "write_file", "list_dir"] {
        let (path, body) = match op {
            "exec" => ("/api/t3code/exec", r#"{"command":"true","timeoutSecs":5}"#),
            "read_file" => ("/api/t3code/file/read", r#"{"path":"/","offset":1}"#),
            "write_file" => ("/api/t3code/file/write", r#"{"path":"/","content":"hi"}"#),
            _ => ("/api/t3code/files", r#"{"path":"/"}"#),
        };
        let a = d.person_send("ada", "POST", path, body.as_bytes());
        expect(&a, 200, path);
        assert_eq!(a.json(), expected(op), "{path}");
        check_asked(&reg, op);
    }
}

#[test]
fn guests_and_callers_without_a_sign_in_are_refused() {
    let reg = Registrar::start(200, graph_answer);
    let (d, _files) = reg.daemon(true);
    let body = r#"{"command":"true"}"#;
    let headers = [("Content-Type", "application/json")];
    let paths = "/api/t3code/exec /api/t3code/file/read /api/t3code/file/write /api/t3code/files"
        .split(' ');
    for path in paths {
        let a = d.person_send("gus", "POST", path, body.as_bytes());
        expect(&a, 403, path);
        let answer = a.json();
        assert_eq!(answer["guest"], true, "{path}");
        assert!(answer["error"].as_str().unwrap().contains("guests cannot"));
        let a = d.call("POST", path, &headers, body.as_bytes());
        expect(&a, 401, path);
    }
    assert!(reg.asked.recv_timeout(Duration::from_millis(200)).is_err());
}

#[test]
fn off_worker_errors_and_edge_refusals_say_why() {
    let off = Registrar::start(200, graph_answer);
    let (d, _files) = off.daemon(false);
    let body = r#"{"command":"true"}"#;
    let a = d.person_send("ada", "POST", "/api/t3code/exec", body.as_bytes());
    expect(&a, 409, "/api/t3code/exec");
    assert_eq!(a.json()["error"], "T3 Code is off on this box");
    assert!(off.asked.recv_timeout(Duration::from_millis(200)).is_err());
    let worker = fixed(
        200,
        r#"{"data":{"t3codeEnv":{"box":"den","answer":{"op":"error","message":"no such file"}}}}"#,
    );
    let (d, _files) = worker.daemon(true);
    let read = r#"{"path":"/nope"}"#;
    let a = d.person_send("ada", "POST", "/api/t3code/file/read", read.as_bytes());
    expect(&a, 400, "/api/t3code/file/read");
    assert_eq!(a.json()["error"], "no such file");
    worker.asked.recv_timeout(Duration::from_secs(30)).unwrap();
    let away = fixed(503, r#"{"error":"no T3 Code box answered"}"#);
    let (d, _files) = away.daemon(true);
    let files = r#"{"path":"/work"}"#;
    let a = d.person_send("ada", "POST", "/api/t3code/files", files.as_bytes());
    expect(&a, 503, "/api/t3code/files");
    assert_eq!(a.json()["error"], "no T3 Code box answered");
    away.asked.recv_timeout(Duration::from_secs(30)).unwrap();
}
