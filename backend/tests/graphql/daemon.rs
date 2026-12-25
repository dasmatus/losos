//! A `lososd` of its own on a free port, and the calls the tests make to it.

use std::fmt::Write as _;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use assert_fs::TempDir;
use serde_json::{json, Value};

/// The headers of a request.
pub(crate) type Headers<'a> = &'a [(&'a str, &'a str)];

#[derive(losos_fields::Fields)]
#[fields(get(dir))]
pub(crate) struct Daemon {
    child: Child,
    port: u16,
    dir: TempDir,
}

/// What it answered: the status, the head as it came, and the JSON body.
#[derive(Debug, losos_fields::Fields)]
#[fields(get, edit(body), take(body))]
pub(crate) struct Reply {
    status: u16,
    head: String,
    body: Value,
}

impl Reply {
    /// The HTTP status of the route behind `field`, when it refused.
    pub(crate) fn refused(&self, field: &str) -> &Value {
        &self.error(field)["extensions"]["status"]
    }

    /// The error of `field`; null when it has none.
    pub(crate) fn error(&self, field: &str) -> &Value {
        let mut errors = self.body["errors"].as_array().into_iter().flatten();
        errors
            .find(|error| error["path"][0] == field)
            .unwrap_or(&Value::Null)
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Daemon {
    /// One with Ada (administrator), Eva (terminal tokens and her account), Noa (no
    /// section) and Gus (guest), LosOS Login at `login` and `seeded` keys.
    pub(crate) fn start(login: &str, seeded: &str) -> Daemon {
        let dir = TempDir::new().unwrap();
        let path = |name: &str| dir.path().join(name);
        let person = |name: &str, groups: &[&str]| json!({ "displayname": name, "password": "x", "groups": groups });
        let users = json!({ "users": {
            "ada": person("Ada", &["losos-admins"]),
            "eva": person("Eva", &["losos-access", "losos-account"]),
            "noa": person("Noa", &[]),
            "gus": person("Gus", &["losos-guests"]),
        }});
        std::fs::create_dir_all(path("state")).unwrap();
        std::fs::write(path("users.yml"), users.to_string()).unwrap();
        std::fs::write(path("oidc-secret"), "s3cret\n").unwrap();
        std::fs::write(path("access-keys.asc"), seeded).unwrap();
        let free = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = free.local_addr().unwrap().port();
        drop(free);
        let child = Command::new(env!("CARGO_BIN_EXE_lososd"))
            .env("LOSOS_NO_DBUS", "1")
            .env("LOSOS_IDENTITY", "losos-login")
            .env("LOSOS_ADMIN_PORT", port.to_string())
            .env("LOSOS_LOGIN_ADDR", login)
            .env("LOSOS_STATE_DIR", path("state"))
            .env("LOSOS_OVERRIDES", path("overrides.nix"))
            .env("LOSOS_ADMIN_TOKEN_FILE", path("token"))
            .env("LOSOS_PEOPLE_FILE", path("users.yml"))
            .env("LOSOS_PEOPLE_DIR", dir.path())
            .env("LOSOS_OIDC_SECRET_FILE", path("oidc-secret"))
            .env("LOSOS_MODERATION_FILE", path("moderation.json"))
            .env("LOSOS_MODERATION_LOG", path("moderation.log"))
            .env("LOSOS_PICTURES_FILE", path("pictures.json"))
            .env("LOSOS_PROFILES_DIR", path("profiles"))
            .env("LOSOS_ROLES_FILE", path("roles.json"))
            .env("LOSOS_TAG_FILE", path("tag.json"))
            .env("LOSOS_ACCESS_DIR", path("access"))
            .env("LOSOS_ACCESS_KEYS_FILE", path("access-keys.asc"))
            .env("RUST_LOG", "warn")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let daemon = Daemon { child, port, dir };
        let deadline = Instant::now() + Duration::from_secs(30);
        while Instant::now() < deadline {
            if daemon.try_send("GET", "/api/health", &[], "").is_some() {
                return daemon;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        panic!("lososd never answered");
    }

    /// One nobody signs in to with a token.
    pub(crate) fn plain() -> Daemon {
        Daemon::start("127.0.0.1:1", "")
    }

    /// The spare key as a header's value.
    pub(crate) fn spare(&self) -> String {
        let token = std::fs::read_to_string(self.dir.path().join("token")).unwrap();
        format!("Bearer {}", token.trim())
    }

    pub(crate) fn try_send(
        &self,
        method: &str,
        path: &str,
        headers: Headers<'_>,
        body: &str,
    ) -> Option<Reply> {
        let mut request =
            format!("{method} {path} HTTP/1.1\r\nHost: mattbox.local\r\nConnection: close\r\n");
        for (name, value) in headers {
            let _ = write!(request, "{name}: {value}\r\n");
        }
        let _ = write!(request, "Content-Length: {}\r\n\r\n{body}", body.len());
        let mut socket = TcpStream::connect(("127.0.0.1", self.port)).ok()?;
        let patience = Some(Duration::from_secs(60));
        socket.set_read_timeout(patience).unwrap();
        socket.write_all(request.as_bytes()).ok()?;
        let mut raw = Vec::new();
        socket.read_to_end(&mut raw).ok()?;
        let raw = String::from_utf8_lossy(&raw);
        let (head, body) = raw.split_once("\r\n\r\n")?;
        Some(Reply {
            status: head.split_whitespace().nth(1)?.parse().ok()?,
            head: head.to_ascii_lowercase(),
            body: serde_json::from_str(body).unwrap_or_else(|_| body.into()),
        })
    }

    pub(crate) fn send(&self, method: &str, path: &str, headers: Headers<'_>, body: &str) -> Reply {
        self.try_send(method, path, headers, body)
            .unwrap_or_else(|| panic!("no answer to {method} {path}"))
    }

    /// `query` by POST, with `headers` saying who asks.
    pub(crate) fn ask(&self, headers: Headers<'_>, query: &str) -> Reply {
        let mut all = vec![("Content-Type", "application/json")];
        all.extend_from_slice(headers);
        let body = json!({ "query": query }).to_string();
        self.send("POST", "/api/graphql", &all, &body)
    }

    /// `query` in the query string of a GET.
    pub(crate) fn look(&self, headers: Headers<'_>, query: &str) -> Reply {
        self.send("GET", &Self::looking(query), headers, "")
    }

    /// The address that asks `query` with a GET.
    pub(crate) fn looking(query: &str) -> String {
        let pairs = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("query", query)
            .finish();
        format!("/api/graphql?{pairs}")
    }
}
