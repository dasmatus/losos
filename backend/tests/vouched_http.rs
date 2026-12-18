//! The vouch endpoint is a people-file write, so a viewer must not reach it.
//!
//! This is the route policy as a client sees it, on a real socket with the
//! same `Remote-User` boundary nginx uses.

use assert_fs::TempDir;
use std::fmt::Write as _;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

struct Daemon {
    child: Child,
    port: u16,
    _dir: TempDir,
    people: std::path::PathBuf,
}

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Daemon {
    fn start() -> Self {
        let dir = TempDir::new().unwrap();
        let people = dir.path().join("users.yml");
        std::fs::write(
            &people,
            serde_json::json!({
                "users": {
                    "vicky": {
                        "disabled": false,
                        "displayname": "Vicky",
                        "password": "$argon2id$not-a-real-hash",
                        "email": "vicky@example.com",
                        "groups": ["losos-viewers"]
                    }
                }
            })
            .to_string(),
        )
        .unwrap();
        let probe = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = probe.local_addr().unwrap().port();
        drop(probe);
        let child = Command::new(env!("CARGO_BIN_EXE_lososd"))
            .env("LOSOS_NO_DBUS", "1")
            .env("LOSOS_STATE_DIR", dir.path().join("state"))
            .env("LOSOS_OVERRIDES", dir.path().join("overrides.nix"))
            .env("LOSOS_ADMIN_TOKEN_FILE", dir.path().join("token"))
            .env("LOSOS_ADMIN_PORT", port.to_string())
            .env("LOSOS_IDENTITY", "losos-login")
            .env("LOSOS_PEOPLE_DIR", dir.path())
            .env("LOSOS_PEOPLE_FILE", &people)
            .env("RUST_LOG", "warn")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let daemon = Daemon {
            child,
            port,
            _dir: dir,
            people,
        };
        let deadline = Instant::now() + Duration::from_secs(20);
        while Instant::now() < deadline {
            if let Some(response) = daemon.request("GET", "/api/health", None, "") {
                if response.starts_with("HTTP/1.1 200") {
                    return daemon;
                }
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        panic!("lososd never answered on {port}");
    }

    fn request(&self, method: &str, path: &str, user: Option<&str>, body: &str) -> Option<String> {
        let mut raw =
            format!("{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n");
        if let Some(user) = user {
            let _ = write!(raw, "Remote-User: {user}\r\n");
        }
        raw.push_str("Content-Type: application/json\r\n");
        let _ = write!(raw, "Content-Length: {}\r\n\r\n{body}", body.len());
        let mut socket = TcpStream::connect(("127.0.0.1", self.port)).ok()?;
        socket
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        socket.write_all(raw.as_bytes()).ok()?;
        let mut answer = String::new();
        socket.read_to_string(&mut answer).ok()?;
        Some(answer)
    }
}

#[test]
fn a_viewer_cannot_vouch_a_person_into_a_new_account() {
    let daemon = Daemon::start();
    let before = std::fs::read_to_string(&daemon.people).unwrap();

    let answer = daemon
        .request(
            "POST",
            "/api/people/vouch",
            Some("vicky"),
            r#"{"assertion":"anything"}"#,
        )
        .expect("no answer from the vouch route");

    assert!(
        answer.starts_with("HTTP/1.1 403"),
        "a viewer reached the vouch route: {answer}"
    );
    assert_eq!(std::fs::read_to_string(&daemon.people).unwrap(), before);
}
