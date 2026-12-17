//! LosOS Reviewer against a real `losos-repos` and real git, with a stand-in
//! for Ollama that answers the way Qwen2.5-Coder 1.5B answered the same
//! kind of question: one true finding, one about a line that is not there,
//! a sentence per file.

use std::fmt::Write as _;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[path = "reviewer/asked.rs"]
mod asked;
#[path = "reviewer/comments.rs"]
mod comments;

struct Server {
    child: Child,
    port: u16,
    admin: String,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

fn start(dir: &Path, model_url: Option<&str>) -> Server {
    let port = free_port();
    let state = dir.join("state");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_losos-repos"));
    cmd.args(["serve", "--state-dir"])
        .arg(&state)
        .args(["--listen", &format!("127.0.0.1:{port}")])
        .stderr(Stdio::null());
    cmd.env_remove("LOSOS_REVIEWER_URL");
    if let Some(url) = model_url {
        cmd.env("LOSOS_REVIEWER_URL", url)
            .env("LOSOS_REVIEWER_MODEL", "qwen2.5-coder:1.5b")
            .env("LOSOS_REVIEWER_CONTEXT", "12288");
    }
    let child = cmd.spawn().unwrap();
    let deadline = Instant::now() + Duration::from_secs(20);
    while TcpStream::connect(("127.0.0.1", port)).is_err() {
        assert!(Instant::now() < deadline, "losos-repos did not start");
        std::thread::sleep(Duration::from_millis(50));
    }
    let admin = std::fs::read_to_string(state.join("admin-token")).unwrap();
    Server {
        child,
        port,
        admin: admin.trim().to_string(),
    }
}

/// Ollama's two routes, answering by which question was asked. Every chat
/// request is kept for the test to read.
fn stand_in(asked: Arc<Mutex<Vec<serde_json::Value>>>) -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let asked = asked.clone();
            std::thread::spawn(move || answer(stream, &asked));
        }
    });
    port
}

fn answer(mut stream: TcpStream, asked: &Mutex<Vec<serde_json::Value>>) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut first = String::new();
    reader.read_line(&mut first).unwrap();
    let mut length = 0;
    loop {
        let mut h = String::new();
        reader.read_line(&mut h).unwrap();
        if h.trim().is_empty() {
            break;
        }
        if let Some(v) = h.to_ascii_lowercase().strip_prefix("content-length:") {
            length = v.trim().parse().unwrap();
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    let reply = if first.starts_with("GET /api/tags") {
        serde_json::json!({ "models": [{ "name": "qwen2.5-coder:1.5b" }] })
    } else {
        let req: serde_json::Value = serde_json::from_slice(&body).unwrap();
        let system = req["messages"][0]["content"].as_str().unwrap().to_string();
        let user = req["messages"][1]["content"].as_str().unwrap().to_string();
        asked.lock().unwrap().push(req);
        let text = if system.starts_with("You are a careful code reviewer") {
            if user.contains("backup.py") && user.contains("shutil.rmtree(target)") {
                // A true finding on line 9, and one on a line the diff
                // does not have.
                "L9: `shutil.rmtree(target)` removes the folder even when the copy failed; check the result of the copy first.\n\nL40: `return None` is never reached."
            } else {
                "LGTM"
            }
        } else if system.starts_with("You describe one file") {
            if user.contains("backup.py") {
                "Adds a backup that copies the data folder and keeps the newest copies."
            } else {
                "Says how the backup works."
            }
        } else {
            "Adds a nightly backup of the data folder and documents it."
        };
        serde_json::json!({
            "message": { "role": "assistant", "content": text },
            "done": true, "prompt_eval_count": 300, "eval_count": 20,
        })
    };
    let data = reply.to_string();
    let _ = write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{data}",
        data.len()
    );
}

fn http(
    port: u16,
    method: &str,
    path: &str,
    auth: Option<&str>,
    body: Option<&str>,
) -> (u16, String) {
    let mut req = format!("{method} {path} HTTP/1.0\r\nHost: 127.0.0.1:{port}\r\n");
    if let Some(a) = auth {
        let _ = write!(req, "Authorization: {a}\r\n");
    }
    if let Some(b) = body {
        let _ = write!(
            req,
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            b.len()
        );
    }
    req.push_str("\r\n");
    if let Some(b) = body {
        req.push_str(b);
    }
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    s.write_all(req.as_bytes()).unwrap();
    let mut out = Vec::new();
    s.read_to_end(&mut out).unwrap();
    let text = String::from_utf8_lossy(&out).into_owned();
    let status = text[9..12].parse().unwrap();
    let body = text
        .split_once("\r\n\r\n")
        .map(|(_, b)| b.to_string())
        .unwrap_or_default();
    (status, body)
}

fn json(s: &str) -> serde_json::Value {
    if s.trim().is_empty() {
        return serde_json::Value::Null;
    }
    serde_json::from_str(s).unwrap_or_else(|_| panic!("not JSON: {s}"))
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_AUTHOR_NAME", "Test")
        .env("GIT_AUTHOR_EMAIL", "test@localhost")
        .env("GIT_COMMITTER_NAME", "Test")
        .env("GIT_COMMITTER_EMAIL", "test@localhost")
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("losos-reviewer-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// An account and a token, made the way lososd makes them.
fn account(s: &Server, login: &str, admin: bool) -> String {
    let a = format!("token {}", s.admin);
    let (status, body) = http(
        s.port,
        "PUT",
        &format!("/api/v1/admin/users/{login}"),
        Some(&a),
        Some(&format!(
            r#"{{"full_name":"{login}","email":"{login}@example.org","admin":{admin}}}"#
        )),
    );
    assert_eq!(status, 200, "{body}");
    let (status, body) = http(
        s.port,
        "POST",
        &format!("/api/v1/admin/users/{login}/tokens"),
        Some(&a),
        Some(r#"{"name":"laptop","scopes":["all"],"replace":true}"#),
    );
    assert_eq!(status, 201, "{body}");
    json(&body)["token"].as_str().unwrap().to_string()
}

const BACKUP: &str = "import shutil\n\n\ndef backup(source, target, keep=[]):\n    \"\"\"Copy source to target, keeping the newest copies.\"\"\"\n    keep.append(target)\n    copied = shutil.copytree(source, target + \".new\")\n    if copied:\n        shutil.rmtree(target)\n    return keep\n";

#[test]
fn without_a_code_model_the_setting_cannot_be_turned_on() {
    let dir = scratch("nomodel");
    let s = start(&dir, None);
    let owner = format!("token {}", account(&s, "notshared", true));
    let (status, _) = http(
        s.port,
        "POST",
        "/api/v1/user/repos",
        Some(&owner),
        Some(r#"{"name":"app","private":true,"auto_init":true}"#),
    );
    assert_eq!(status, 201);
    let (status, body) = http(
        s.port,
        "GET",
        "/api/v1/repos/notshared/app/ai-review",
        Some(&owner),
        None,
    );
    assert_eq!(status, 200);
    assert_eq!(json(&body)["available"], false);
    let (status, body) = http(
        s.port,
        "PUT",
        "/api/v1/repos/notshared/app/ai-review",
        Some(&owner),
        Some(r#"{"enabled":true}"#),
    );
    assert_eq!(status, 422, "{body}");
    let body = json(&body);
    let message = body["message"].as_str().unwrap();
    assert!(message.contains("code model"), "{message}");
    assert!(message.contains("Build with AI"), "{message}");
    assert!(message.contains("master AI switch off"), "{message}");
}
