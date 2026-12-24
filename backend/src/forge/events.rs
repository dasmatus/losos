//! What happened in LosOS Repos, told to whoever wants to know.
//!
//! Two kinds of consumer. Code inside `losos-repos` (the AI reviewer)
//! registers a callback with [`subscribe`]. Services outside it get the
//! event as JSON on a Unix socket: Mesh CI's `/run/losos-ci/events.sock`
//! (`--events-socket`, backend/src/ci/). Delivery to a socket is fire and
//! forget, on a thread of its own, with a two-second budget: a missing
//! socket (CI is off on this box) or a slow one is a line in the debug log
//! and never holds a push up.

use super::db::Repo;
use losos_forge_core::events::Delivery;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::Duration;

pub use losos_forge_core::events::{Event, PullRequest};

type Consumer = Box<dyn Fn(&Event) + Send + Sync>;
type Shared = std::sync::Arc<dyn Fn(&Event) + Send + Sync>;

fn consumers() -> &'static Mutex<Vec<Shared>> {
    static C: OnceLock<Mutex<Vec<Shared>>> = OnceLock::new();
    C.get_or_init(|| Mutex::new(Vec::new()))
}

fn sockets() -> &'static Mutex<Vec<PathBuf>> {
    static S: OnceLock<Mutex<Vec<PathBuf>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(Vec::new()))
}

/// Call `f` with every event from now on, on the thread that made it.
pub fn subscribe(f: Consumer) {
    consumers()
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(std::sync::Arc::from(f));
}

/// Send every event from now on to the socket at `path` as well.
pub fn deliver_to(path: PathBuf) {
    sockets()
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(path);
}

/// Tell everyone.
pub fn emit(event: &Event) {
    // Called with the list unlocked: a consumer may emit an event of its
    // own (the tracker closes an issue for a push and says so).
    let listeners = consumers()
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone();
    for c in listeners {
        c(event);
    }
    let targets = sockets()
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone();
    if targets.is_empty() {
        return;
    }
    let body = event.to_json().to_string();
    std::thread::spawn(move || {
        for path in targets {
            if let Err(e) = post(&path, &body) {
                tracing::debug!(socket = %path.display(), error = %e, "an event was not delivered");
            }
        }
    });
}

/// `POST /events` over a Unix socket. Only the status line is read.
fn post(path: &std::path::Path, body: &str) -> std::io::Result<()> {
    let mut s = std::os::unix::net::UnixStream::connect(path)?;
    s.set_write_timeout(Some(Duration::from_secs(2)))?;
    s.set_read_timeout(Some(Duration::from_secs(2)))?;
    s.write_all(Delivery::request(body).as_bytes())?;
    let mut head = [0u8; 12];
    s.read_exact(&mut head)?;
    Delivery::taken(&head).map_err(std::io::Error::other)
}

/// A push moved `changes` (`(ref, old, new)`, git's hook shape).
pub fn pushed(repo: &Repo, pusher: &str, changes: &[(String, String, String)]) {
    for (name, before, after) in changes {
        if let Some(event) = Event::push(repo, pusher, name, before, after) {
            emit(&event);
        }
    }
}

/// A pull request changed ([`Event::pull_request`]).
pub fn pull_request(action: &str, repo: &Repo, pr: PullRequest) {
    emit(&Event::pull_request(action, repo, pr));
}

/// An issue changed ([`Event::issue`]).
pub fn issue(action: &str, repo: &Repo, number: i64, key: Option<&str>, title: &str, author: &str) {
    emit(&Event::issue(action, repo, number, key, title, author));
}

/// A check on `sha` reached `state`, which is an event once it finished.
pub fn status(repo: &Repo, sha: &str, context: &str, state: &str, description: &str) {
    if let Some(event) = Event::status(repo, sha, context, state, description) {
        emit(&event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use losos_forge_core::paths::CommitId;
    use serde_json::Value;
    use std::sync::Arc;

    fn repo() -> Repo {
        Repo {
            id: 1,
            owner_id: 1,
            owner: "matus".into(),
            name: "site".into(),
            description: String::new(),
            private: true,
            visibility: crate::forge::db::Visibility::Private,
            default_branch: "main".into(),
            fork_of: None,
            created: String::new(),
            updated: String::new(),
            chat_room: Some("!room:mattbox.local".into()),
        }
    }

    #[test]
    fn pushes_reach_subscribers_and_the_socket() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let s2 = seen.clone();
        subscribe(Box::new(move |e| s2.lock().unwrap().push(e.clone())));

        let dir = tempfile::tempdir().unwrap();
        let sock = dir.path().join("events.sock");
        let listener = std::os::unix::net::UnixListener::bind(&sock).unwrap();
        deliver_to(sock);
        let server = std::thread::spawn(move || {
            let (mut c, _) = listener.accept().unwrap();
            // The head and the body can arrive in separate reads on a busy
            // machine: read until the body is as long as its header says.
            let mut request = Vec::new();
            let mut buf = vec![0u8; 4096];
            loop {
                let n = c.read(&mut buf).unwrap();
                request.extend_from_slice(&buf[..n]);
                let text = String::from_utf8_lossy(&request);
                let done = text.split_once("\r\n\r\n").is_some_and(|(head, body)| {
                    let length = head
                        .lines()
                        .find_map(|l| {
                            l.to_ascii_lowercase()
                                .strip_prefix("content-length:")
                                .map(|v| v.trim().parse::<usize>().unwrap())
                        })
                        .unwrap_or(0);
                    body.len() >= length
                });
                if done || n == 0 {
                    break;
                }
            }
            c.write_all(b"HTTP/1.1 204 No Content\r\n\r\n").unwrap();
            String::from_utf8_lossy(&request).to_string()
        });

        let a = "a".repeat(40);
        pushed(
            &repo(),
            "matus",
            &[
                ("refs/heads/main".into(), CommitId::none().into(), a.clone()),
                ("refs/heads/old".into(), a.clone(), CommitId::none().into()),
            ],
        );
        let request = server.join().unwrap();
        assert!(request.starts_with("POST /events HTTP/1.1"));
        let body: Value = serde_json::from_str(request.split("\r\n\r\n").nth(1).unwrap()).unwrap();
        assert_eq!(body["kind"], "push");
        assert_eq!(body["ref"], "refs/heads/main");
        assert_eq!(body["after"], a);
        assert_eq!(body["private"], true);
        assert_eq!(body["chatRoom"], "!room:mattbox.local");
        // The deletion is not an event.
        let seen = seen.lock().unwrap();
        assert!(seen
            .iter()
            .all(|e| !matches!(e, Event::Push { after, .. } if after == CommitId::none())));
    }
}
