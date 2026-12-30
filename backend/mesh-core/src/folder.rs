//! The mesh's folder on hivemind's control socket: its id and key, the line
//! a command is sent as, and what the answer means. The folder's key is no
//! secret, because the signatures decide what is taken.

use alloc::string::{String, ToString as _};
use alloc::vec::Vec;

use crate::digest::Hex;

/// One box's copy in the folder: its name, its text and its signature file.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, set(text), build)]
pub struct MeshCopy {
    box_name: String,
    text: String,
    seal: Option<String>,
}

impl MeshCopy {
    /// What a mark records this copy by: the SHA-256 of its text and seal.
    #[must_use]
    pub fn sha(&self) -> String {
        let mut bytes = self.text.clone().into_bytes();
        bytes.push(0);
        bytes.extend(self.seal.as_deref().unwrap_or_default().as_bytes());
        Hex::sha256(&bytes)
    }
}

/// A folder's id and key, the SHA-256 of two labels every box knows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderKeys {
    id: String,
    key: String,
}

impl FolderKeys {
    /// The folder of the shared configuration.
    #[must_use]
    pub fn configuration() -> Self {
        Self::named(
            "losos mesh configuration folder v1",
            "losos mesh configuration key v1",
        )
    }

    /// The folder whose id and key are the SHA-256 of these two labels.
    #[must_use]
    pub fn named(folder: &str, key: &str) -> Self {
        Self {
            id: Hex::sha256(folder.as_bytes())[..32].to_string(),
            key: Hex::sha256(key.as_bytes()),
        }
    }

    /// `command` about the folder's id alone, as what a box says itself is
    /// asked for: such a word is in no folder, so it needs no key.
    #[must_use]
    pub fn topic_line(&self, command: &str, words: &[&str]) -> String {
        let mut line = [command, &self.id].join("\t");
        for word in words {
            line.push('\t');
            line.push_str(word);
        }
        line.push('\n');
        line
    }

    /// `command` as hivemind reads it: the command, the folder's id and key,
    /// then `words`, with tabs between and a newline at the end.
    #[must_use]
    pub fn line(&self, command: &str, words: &[&str]) -> String {
        let mut line = [command, &self.id, &self.key].join("\t");
        for word in words {
            line.push('\t');
            line.push_str(word);
        }
        line.push('\n');
        line
    }
}

/// hivemind's one-line answer to a command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// It did it; what it said.
    Done(String),
    /// Nothing is at that path.
    Missing,
}

/// hivemind did not do what it was asked.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Unanswered {
    #[error("hivemind refused `{command}`: {why}")]
    Refused { command: String, why: String },
    #[error("hivemind answered `{command}` with {reply:?}")]
    Garbled { command: String, reply: String },
}

impl Answer {
    /// How hivemind says a path is not in the folder (`Error::Missing`).
    fn nothing_here() -> &'static str {
        "the object is not here"
    }

    /// Read the reply to `command`.
    ///
    /// # Errors
    /// When hivemind refused, or said something it never says.
    pub fn read(command: &str, reply: &str) -> Result<Self, Unanswered> {
        let reply = reply.trim_end_matches('\n');
        match reply.split_once('\t').unwrap_or((reply, "")) {
            ("ok", rest) => Ok(Self::Done(rest.to_string())),
            ("error", why) if why == Self::nothing_here() => Ok(Self::Missing),
            ("error", why) => Err(Unanswered::Refused {
                command: command.to_string(),
                why: why.to_string(),
            }),
            _ => Err(Unanswered::Garbled {
                command: command.to_string(),
                reply: reply.to_string(),
            }),
        }
    }

    /// The names in a `list` answer, comma separated.
    #[must_use]
    pub fn names(listed: &str) -> Vec<String> {
        listed
            .split(',')
            .filter(|name| !name.is_empty())
            .map(str::to_string)
            .collect()
    }
}

/// What a paired box says itself: its name in hivemind, and the text.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Word {
    peer: String,
    text: String,
}

impl Word {
    /// The words of a `hear` answer: names and hex in turn. One that is no
    /// text is left out.
    #[must_use]
    pub fn all(heard: &str) -> Vec<Self> {
        let words: Vec<&str> = heard.split('\t').collect();
        words
            .as_chunks::<2>()
            .0
            .iter()
            .filter_map(|[peer, hex]| {
                let text = String::from_utf8(Carried::unpack(hex)?).ok()?;
                Some(Self::new((*peer).to_string(), text))
            })
            .collect()
    }
}

/// A file's bytes as they travel on the control socket, in hex.
pub struct Carried;

impl Carried {
    #[must_use]
    pub fn pack(bytes: &[u8]) -> String {
        Hex::encode(bytes)
    }

    #[must_use]
    pub fn unpack(text: &str) -> Option<Vec<u8>> {
        Hex::decode(text)
    }
}
