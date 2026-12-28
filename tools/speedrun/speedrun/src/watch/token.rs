//! What a command and the watcher say to each other.

use std::path::{Path, PathBuf};

/// A point in one watcher's life: its random epoch and an event count.
#[derive(Clone, Copy, PartialEq, Eq, Debug, losos_fields::Fields)]
#[fields(get, new)]
pub(crate) struct Token {
    epoch: u64,
    seq: u64,
}

/// The watcher's answer to "what changed since this token".
pub(crate) enum WatchAnswer {
    /// Walk everything; the token is good for next time.
    Full(Token),
    /// Only these paths (relative, files or folders) may have changed.
    Changes(Token, Vec<String>),
}

/// The files a watcher keeps in a workspace's meta folder.
#[derive(Clone, Copy)]
pub(crate) enum WatchFile {
    Socket,
    Token,
    Cookies,
}

impl WatchFile {
    /// This file's path under `meta`.
    pub(crate) fn under(self, meta: &Path) -> PathBuf {
        meta.join(match self {
            Self::Socket => "watch.sock",
            Self::Token => "watch-token",
            Self::Cookies => "watch-cookies",
        })
    }
}

impl Token {
    /// The token as text: hex epoch, a space, the count.
    pub(crate) fn to_text(self) -> String {
        format!("{:x} {}", self.epoch, self.seq)
    }

    /// A token from `to_text`'s form.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let (epoch, seq) = text.trim().split_once(' ')?;
        Some(Token {
            epoch: u64::from_str_radix(epoch, 16).ok()?,
            seq: seq.parse().ok()?,
        })
    }
}

impl WatchAnswer {
    /// The bytes on the wire: a header line, then NUL-ended paths.
    pub(crate) fn to_bytes(&self) -> Vec<u8> {
        match self {
            Self::Full(t) => format!("full {}\n", t.to_text()).into_bytes(),
            Self::Changes(t, paths) => {
                let mut out = format!("changes {}\n", t.to_text()).into_bytes();
                for p in paths {
                    out.extend_from_slice(p.as_bytes());
                    out.push(0);
                }
                out
            }
        }
    }

    /// An answer from `to_bytes`'s form; `None` on anything else.
    pub(crate) fn parse(bytes: &[u8]) -> Option<Self> {
        let end = bytes.iter().position(|&b| b == b'\n')?;
        let head = std::str::from_utf8(&bytes[..end]).ok()?;
        let (kind, token) = head.split_once(' ')?;
        let token = Token::parse(token)?;
        match kind {
            "full" => Some(Self::Full(token)),
            "changes" => {
                let body = &bytes[end + 1..];
                let mut paths = Vec::new();
                for part in body.split(|&b| b == 0).filter(|p| !p.is_empty()) {
                    paths.push(String::from_utf8(part.to_vec()).ok()?);
                }
                Some(Self::Changes(token, paths))
            }
            _ => None,
        }
    }
}
