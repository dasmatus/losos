//! A command asking the watcher, if one runs, what changed.

use super::{Token, WatchAnswer, WatchFile};
use crate::repo::Repo;
use std::fs;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

/// How long a command waits on the watcher before walking everything.
#[derive(Clone, Copy)]
pub(crate) enum AskLimit {
    Millis = 2000,
}

impl AskLimit {
    fn duration(self) -> Duration {
        Duration::from_millis(self as u64)
    }
}

impl Repo {
    /// The watcher's answer for this worktree, or `None` when no watcher
    /// answers (none started, stopped, too slow, or `SPEEDRUN_WATCH=off`).
    pub(crate) fn ask_watcher(&self) -> Option<WatchAnswer> {
        if std::env::var_os("SPEEDRUN_WATCH").is_some_and(|v| v == "off") {
            return None;
        }
        let meta = self.meta_dir(self.workspace());
        let socket = WatchFile::Socket.under(&meta);
        if !socket.exists() {
            return None;
        }
        let since = fs::read_to_string(WatchFile::Token.under(&meta))
            .ok()
            .and_then(|t| Token::parse(&t))
            .map_or_else(|| "-".to_string(), Token::to_text);
        let mut stream = UnixStream::connect(&socket).ok()?;
        stream
            .set_read_timeout(Some(AskLimit::Millis.duration()))
            .ok()?;
        stream
            .set_write_timeout(Some(AskLimit::Millis.duration()))
            .ok()?;
        stream
            .write_all(format!("since {since}\n").as_bytes())
            .ok()?;
        stream.shutdown(std::net::Shutdown::Write).ok()?;
        let mut bytes = Vec::new();
        stream.read_to_end(&mut bytes).ok()?;
        WatchAnswer::parse(&bytes)
    }

    /// Keep `token` for the next command: written only once the stat
    /// cache it vouches for is saved.
    pub(crate) fn remember_watch_token(&self, token: Token) {
        let path = WatchFile::Token.under(&self.meta_dir(self.workspace()));
        let tmp = path.with_extension("tmp");
        if fs::write(&tmp, token.to_text()).is_ok() {
            let _ = fs::rename(&tmp, &path);
        }
    }
}
