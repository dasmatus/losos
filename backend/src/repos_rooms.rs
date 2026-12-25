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

use losos_forge_core::rooms::{EventAnswer, EventHead, HeadStep, RoomNames, Wording};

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
        self.read().get(&RoomNames::key(owner, repo)).cloned()
    }

    /// Remember the room of `owner/repo`.
    /// # Errors
    /// When the rooms file cannot be written.
    pub fn set(&self, owner: &str, repo: &str, room: &str) -> anyhow::Result<()> {
        let _held = self.lock.lock();
        let mut all = self.read();
        all.insert(RoomNames::key(owner, repo), room.to_string());
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(&all)?)?;
        std::fs::rename(&tmp, &self.path)?;
        Ok(())
    }

    /// What an event says in its repository's room on the box `server`, if
    /// anything; `owner` is the chat address of the box's owner.
    #[must_use]
    pub fn notice(event: &Value, server: &str, owner: &str) -> Option<crate::chat::Notice> {
        let account = crate::app_names::OWNER_ACCOUNT;
        let who = |login: &str| RoomNames::address(login, server, account, owner);
        let said = Wording::notice(event, &format!("https://{server}"), &who)?;
        Some(crate::chat::Notice::new(
            said.text().clone(),
            said.html().clone(),
        ))
    }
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
    let mut head = EventHead::default();
    let mut line = String::new();
    loop {
        line.clear();
        if reader.by_ref().take(8192).read_line(&mut line)? == 0 {
            return Ok(None);
        }
        match head.line(&line) {
            HeadStep::More => {}
            HeadStep::Body => break,
            HeadStep::NotFound => {
                conn.write_all(EventAnswer::NotFound.as_str().as_bytes())?;
                return Ok(None);
            }
        }
    }
    let Some(length) = head.body_length() else {
        conn.write_all(EventAnswer::TooLarge.as_str().as_bytes())?;
        return Ok(None);
    };
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body)?;
    conn.write_all(EventAnswer::Taken.as_str().as_bytes())?;
    Ok(serde_json::from_slice(&body).ok())
}

#[cfg(test)]
mod tests;
