//! Store mutating routes as a signed-in person who is not an administrator
//! meets them: a real `lososd`, a real socket, and `Remote-User` the way
//! nginx names people after LosOS Login.

use assert_fs::TempDir;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const SERVICE_ID: &str = "ins-serviceaaaaaaaa";
const MCP_ID: &str = "ins-mcpbbbbbbbbbbbb";
const SHARE_TOKEN: &str = "share-cccccccccccccccc";

struct Daemon {
    child: Child,
    port: u16,
    _dir: TempDir,
}

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Daemon {
    fn start() -> Daemon {
        let dir = TempDir::new().unwrap();
        std::fs::write(
            dir.path().join("users.yml"),
            json!({"users": {
                "ada": {"displayname": "Ada Lovelace", "password": "$argon2id$secret-hash",
                        "groups": ["losos-admins"]},
                "eva": {"displayname": "Eva", "password": "$argon2id$evas-hash",
                        "groups": []},
            }})
            .to_string(),
        )
        .unwrap();
        let port = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        std::fs::create_dir_all(dir.path().join("state/store/installed")).unwrap();
        std::fs::write(
            dir.path().join("state/store/store.json"),
            seeded_store().to_string(),
        )
        .unwrap();
        let child = Command::new(env!("CARGO_BIN_EXE_lososd"))
            .env("LOSOS_NO_DBUS", "1")
            .env("LOSOS_STATE_DIR", dir.path().join("state"))
            .env("LOSOS_OVERRIDES", dir.path().join("overrides.nix"))
            .env("LOSOS_ADMIN_TOKEN_FILE", dir.path().join("token"))
            .env("LOSOS_ADMIN_PORT", port.to_string())
            .env("LOSOS_PEOPLE_FILE", dir.path().join("users.yml"))
            .env("LOSOS_PEOPLE_DIR", dir.path())
            .env("LOSOS_IDENTITY", "authelia")
            .env("RUST_LOG", "warn")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let d = Daemon {
            child,
            port,
            _dir: dir,
        };
        let deadline = Instant::now() + Duration::from_secs(30);
        while Instant::now() < deadline {
            if d.try_send("GET", "/api/health", &[], "").is_some() {
                return d;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        panic!("lososd never answered");
    }

    fn try_send(
        &self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> Option<(u16, Value)> {
        let mut request =
            format!("{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n");
        for (name, value) in headers {
            request.push_str(&format!("{name}: {value}\r\n"));
        }
        request.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        ));
        let mut socket = TcpStream::connect(("127.0.0.1", self.port)).ok()?;
        socket
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        socket.write_all(request.as_bytes()).ok()?;
        let mut raw = Vec::new();
        socket.read_to_end(&mut raw).ok()?;
        let raw = String::from_utf8_lossy(&raw);
        let status = raw.split_whitespace().nth(1)?.parse().ok()?;
        let body = raw.split_once("\r\n\r\n").map(|(_, b)| b).unwrap_or("");
        Some((
            status,
            serde_json::from_str(body).unwrap_or(Value::String(body.into())),
        ))
    }

    fn as_person(&self, name: &str, method: &str, path: &str, body: &str) -> (u16, Value) {
        self.try_send(method, path, &[("Remote-User", name)], body)
            .unwrap_or_else(|| panic!("no answer to {method} {path} as {name}"))
    }
}

fn seeded_store() -> Value {
    json!({
        "installed": [
            {
                "id": SERVICE_ID,
                "itemId": "service:dockerhub:postgres",
                "kind": "service",
                "name": "Postgres",
                "source": "Docker Hub",
                "publisher": "library",
                "installRef": "postgres:latest",
                "target": "box",
                "installedAt": "2026-01-01T00:00:00Z"
            },
            {
                "id": MCP_ID,
                "itemId": "mcp:curated:filesystem",
                "kind": "mcp",
                "name": "filesystem",
                "source": "MCPHub",
                "publisher": "Model Context Protocol",
                "installRef": "npm:@modelcontextprotocol/server-filesystem",
                "target": "box",
                "installedAt": "2026-01-01T00:00:00Z"
            }
        ],
        "shares": [
            {
                "token": SHARE_TOKEN,
                "mode": "link",
                "item": {
                    "id": "tag-assistant:loso",
                    "kind": "config",
                    "name": "Loso",
                    "summary": "A configuration from this box.",
                    "source": "This box",
                    "publisher": "LosOS",
                    "installRef": "tag-assistant:loso"
                },
                "url": null,
                "repoUrl": null,
                "signature": null,
                "createdAt": "2026-01-01T00:00:00Z",
                "expiresAt": null
            }
        ]
    })
}

#[test]
fn a_person_who_is_not_an_administrator_is_forbidden_from_store_mutations() {
    let d = Daemon::start();

    let (status, body) = d.as_person(
        "eva",
        "DELETE",
        &format!("/api/store/installed/{SERVICE_ID}"),
        "",
    );
    assert_eq!(status, 403, "remove a service: {body}");

    let (status, body) = d.as_person(
        "eva",
        "POST",
        "/api/store/share",
        &json!({ "itemId": "tag-assistant:loso", "mode": "link" }).to_string(),
    );
    assert_eq!(status, 403, "create a share: {body}");

    let (status, body) = d.as_person(
        "eva",
        "DELETE",
        &format!("/api/store/share/{SHARE_TOKEN}"),
        "",
    );
    assert_eq!(status, 403, "revoke a share: {body}");

    let (status, body) = d.as_person(
        "eva",
        "DELETE",
        &format!("/api/store/installed/{MCP_ID}"),
        "",
    );
    assert_eq!(status, 200, "remove an MCP still matches install: {body}");
    assert_eq!(body["deleted"], true);

    let (status, body) = d.as_person(
        "ada",
        "DELETE",
        &format!("/api/store/installed/{SERVICE_ID}"),
        "",
    );
    assert_eq!(status, 200, "an administrator may remove a service: {body}");
    assert_eq!(body["deleted"], true);
}
