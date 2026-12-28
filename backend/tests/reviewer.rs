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

#[path = "reviewer/account.rs"]
mod account;
#[path = "reviewer/asked.rs"]
mod asked;
#[path = "reviewer/comments.rs"]
mod comments;
#[path = "reviewer/server.rs"]
mod server;

mod repos_graph;
use account::account;
use repos_graph::Question;
use serde_json::{json, Value};
use server::Server;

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
        .map_or_default(|(_, b)| b.to_string());
    (status, body)
}

/// Asks LosOS Repos for one field over GraphQL; status and value.
fn ask(port: u16, field: &str, auth: Option<&str>, given: Value) -> (u16, Value) {
    let question = Question::new(field, given);
    let (status, text) = http(port, "POST", "/api/graphql", auth, Some(&question.body()));
    question.answer(status, &text)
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

const BACKUP: &str = "import shutil\n\n\ndef backup(source, target, keep=[]):\n    \"\"\"Copy source to target, keeping the newest copies.\"\"\"\n    keep.append(target)\n    copied = shutil.copytree(source, target + \".new\")\n    if copied:\n        shutil.rmtree(target)\n    return keep\n";

#[test]
fn without_a_code_model_the_setting_cannot_be_turned_on() {
    let dir = scratch("nomodel");
    let s = Server::start(&dir, None);
    let owner = format!("token {}", account(&s, "notshared", true));
    let (status, _) = ask(
        s.port(),
        "repoCreate",
        Some(&owner),
        json!({ "input": { "name": "app", "private": true, "auto_init": true } }),
    );
    assert_eq!(status, 200);
    let (status, body) = ask(
        s.port(),
        "aiReviewSetting",
        Some(&owner),
        json!({ "owner": "notshared", "repo": "app" }),
    );
    assert_eq!(status, 200);
    assert_eq!(body["available"], false);
    let (status, body) = ask(
        s.port(),
        "aiReviewSet",
        Some(&owner),
        json!({ "owner": "notshared", "repo": "app", "input": { "enabled": true } }),
    );
    assert_eq!(status, 422, "{body}");
    let message = body["message"].as_str().unwrap();
    assert!(message.contains("code model"), "{message}");
    assert!(message.contains("Build with AI"), "{message}");
    assert!(message.contains("master AI switch off"), "{message}");
}
