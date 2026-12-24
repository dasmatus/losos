//! Chat rooms of LosOS Repos repositories.
//!
//! An administrator of a repository may give it a room in LosOS Chat
//! (`POST /api/chat/git-room`, from the repository's settings page). lososd
//! makes the room as that person, puts LosOS Repos's account
//! (`@losos-repos:<server>`, [`crate::chat::Bot::Repos`]) in it, tells LosOS Repos
//! the room's ID, which the repository's pages link to, and keeps which room
//! is whose in `git-rooms.json` beside its state.
//!
//! LosOS Repos sends what happens (`crate::forge::events`) to a socket of
//! lososd's whose directory only LosOS Repos's group may enter
//! (`modules/chat.nix`). An event of a repository whose room lososd made is
//! posted there as a notice; any other is dropped, so a room ID set by hand
//! through LosOS Repos's API never gets anything.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use serde_json::Value;

use crate::chat::Notice;

/// The largest event body taken.
const MAX_EVENT: usize = 64 * 1024;

/// Which room lososd made for which repository.
pub struct Rooms {
    path: PathBuf,
    lock: Mutex<()>,
}

impl Rooms {
    #[must_use]
    pub fn from_env() -> Rooms {
        Rooms::at(
            std::env::var_os("LOSOS_REPOS_ROOMS_FILE")
                .or_else(|| std::env::var_os("LOSOS_GIT_ROOMS_FILE"))
                .map_or_else(|| "/var/lib/losos/git-rooms.json".into(), PathBuf::from),
        )
    }

    #[must_use]
    pub fn at(path: PathBuf) -> Rooms {
        Rooms {
            path,
            lock: Mutex::new(()),
        }
    }

    fn read(&self) -> BTreeMap<String, String> {
        std::fs::read(&self.path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    /// The room lososd made for `owner/repo`.
    pub fn get(&self, owner: &str, repo: &str) -> Option<String> {
        let _held = self.lock.lock();
        self.read().get(&key(owner, repo)).cloned()
    }

    /// Remember the room of `owner/repo`.
    /// # Errors
    /// When the rooms file cannot be written.
    pub fn set(&self, owner: &str, repo: &str, room: &str) -> anyhow::Result<()> {
        let _held = self.lock.lock();
        let mut all = self.read();
        all.insert(key(owner, repo), room.to_string());
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(&all)?)?;
        std::fs::rename(&tmp, &self.path)?;
        Ok(())
    }
}

fn key(owner: &str, repo: &str) -> String {
    format!("{owner}/{repo}")
}

/// A name LosOS Repos uses for an account or a repository: what may travel
/// in its paths.
#[must_use]
pub fn plain_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 100
        && !s.starts_with('.')
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
}

/// A LosOS Repos login as a chat address: `eva@kitchenbox.local`, someone of
/// another box, is `@eva:kitchenbox.local`; `owner_account` is the box
/// owner's (`notshared`), shown as `owner`; anyone else is on this server.
#[must_use]
pub fn address(login: &str, server: &str, owner_account: &str, owner: &str) -> String {
    if let Some((name, home)) = login.split_once('@') {
        return format!("@{name}:{home}");
    }
    if login == owner_account && !owner.is_empty() {
        return owner.to_string();
    }
    format!("@{login}:{server}")
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn field<'a>(event: &'a Value, k: &str) -> &'a str {
    event.get(k).and_then(Value::as_str).unwrap_or("")
}

fn short(sha: &str) -> &str {
    sha.get(..7).unwrap_or(sha)
}

/// What a LosOS Repos event says in its repository's room, or `None` for an
/// event nobody needs to read there. `who` turns a login into a chat
/// address ([`address`]); `base` is `https://<box>`.
pub fn notice(event: &Value, base: &str, who: &dyn Fn(&str) -> String) -> Option<Notice> {
    let (owner, repo) = (field(event, "owner"), field(event, "repo"));
    if !plain_name(owner) || !plain_name(repo) {
        return None;
    }
    let page = format!("{base}/repos/{owner}/{repo}");
    let (text, html, link) = notice::Wording { event, page, who }.said()?;
    Some(Notice {
        text: format!("{text}\n{link}"),
        html,
    })
}

/// Take LosOS Repos's events on the Unix socket at `path`, one `POST /events`
/// per connection: answer 204 at once and hand each body to `handle` on a
/// thread of its own. The socket's directory is its gate.
/// # Errors
/// When the socket cannot be bound.
pub fn listen(
    path: &Path,
    handle: impl Fn(Value) + Send + 'static,
) -> anyhow::Result<std::thread::JoinHandle<()>> {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::remove_file(path);
    let listener = std::os::unix::net::UnixListener::bind(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o666))?;
    tracing::info!(socket = %path.display(), "taking LosOS Repos's events for chat rooms");
    Ok(std::thread::spawn(move || {
        for conn in listener.incoming() {
            let Ok(conn) = conn else { continue };
            match read_event(&conn) {
                Ok(Some(event)) => handle(event),
                Ok(None) => {}
                Err(e) => tracing::debug!(error = %e, "a LosOS Repos event was not read"),
            }
        }
    }))
}

fn read_event(mut conn: &std::os::unix::net::UnixStream) -> std::io::Result<Option<Value>> {
    conn.set_read_timeout(Some(Duration::from_secs(2)))?;
    conn.set_write_timeout(Some(Duration::from_secs(2)))?;
    let mut reader = BufReader::new(conn.try_clone()?);
    let mut length = None;
    let mut line = String::new();
    let mut first = true;
    loop {
        line.clear();
        if reader.by_ref().take(8192).read_line(&mut line)? == 0 {
            return Ok(None);
        }
        let l = line.trim_end();
        if first {
            first = false;
            if !l.starts_with("POST /events ") {
                conn.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n")?;
                return Ok(None);
            }
            continue;
        }
        if l.is_empty() {
            break;
        }
        if let Some((k, v)) = l.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-length") {
                length = v.trim().parse::<usize>().ok();
            }
        }
    }
    let Some(length) = length.filter(|n| *n <= MAX_EVENT) else {
        conn.write_all(b"HTTP/1.1 413 Payload Too Large\r\nContent-Length: 0\r\n\r\n")?;
        return Ok(None);
    };
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body)?;
    conn.write_all(b"HTTP/1.1 204 No Content\r\nContent-Length: 0\r\n\r\n")?;
    Ok(serde_json::from_slice(&body).ok())
}

mod notice;
#[cfg(test)]
mod tests;
