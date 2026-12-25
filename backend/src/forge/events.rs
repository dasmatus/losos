//! What happened in LosOS Repos, told to whoever wants to know.
//!
//! Two kinds of consumer. Code inside `losos-repos` (the AI reviewer)
//! registers a callback with [`subscribe`]. Services outside it get the
//! event as JSON on a Unix socket: Mesh CI's `/run/losos-ci/events.sock`
//! (`--events-socket`, backend/src/ci/). Delivery is fire and forget, on a
//! thread of its own, with a two-second budget: a missing socket (CI is off
//! here) or a slow one is a debug line and never holds a push up.

use super::db::Repo;
use losos_forge_core::events::Delivery;
use losos_states::State;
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
pub fn status(repo: &Repo, sha: &str, context: &str, state: State, description: &str) {
    if let Some(event) = Event::status(repo, sha, context, state, description) {
        emit(&event);
    }
}

#[cfg(test)]
mod tests;
