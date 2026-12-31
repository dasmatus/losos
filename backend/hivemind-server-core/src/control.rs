//! The control socket only lososd (root) opens: one line in, one line
//! out, words split by tabs. A reply is `ok` and its words, or `error`
//! and a reason. Keys arrive here only for a session and are never kept.

// The commands and what each is answered with:
//
//   pair-show                          -> ok <code>
//   pair-type <url> <code>             -> ok <box>
//   write <person> <key> <path> <hex>  -> ok <root>     (home box)
//   read <person> <key> <path>         -> ok <hex>      (fetches lazily)
//   push <person> <box>[,<box>...]     -> ok            (home under load)
//   signed-in <person> <box>           -> ok <dropped>  (home)
//   end <person>                       -> ok            (candidate)
//   share <folder> <key>               -> ok <root>     (every paired box)
//   list <folder> <key> <path or />    -> ok <name>,... (a shared folder)
//   say <topic> <hex>                  -> ok            (for paired boxes)
//   hear <topic>                       -> ok <box> <hex>... (pairs)
//   peers                              -> ok <box> <url> <key>... (triples)
//   card                               -> ok <box> <port> <public hex>
//   pool <gateway> [<box> <port> <public hex>]... -> ok   (its list anew)
//   pooled                             -> ok <box> <url> <key>... (triples)
//
// A shared folder (the server's `shared` module) takes `write` and `read` too.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::hex::Hex;
use crate::listed::Listed;
use crate::peer::Peer;

/// One request on the control socket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    PairShow,
    PairType { url: String, code: String },
    Write { session: Open, body: Vec<u8> },
    Read { session: Open },
    Push { person: String, to: Vec<String> },
    SignedIn { person: String, at: String },
    End { person: String },
    Share { session: Open },
    List { session: Open },
    Say { topic: String, body: Vec<u8> },
    Hear { topic: String },
    Peers,
    Card,
    Pool { gateway: String, boxes: Vec<Peer> },
    Pooled,
}

/// A person's hive opened for one request: their id, key and a path.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(person, path), copy(key))]
pub struct Open {
    person: String,
    key: [u8; 32],
    path: Vec<String>,
}

impl Command {
    /// # Errors
    /// A short reason when `line` is not one command.
    pub fn parse(line: &str) -> Result<Self, &'static str> {
        let words: Vec<&str> = line.trim_end_matches(['\r', '\n']).split('\t').collect();
        let person = |w: &str| {
            (!w.is_empty() && w.bytes().all(|b| b.is_ascii_hexdigit()))
                .then(|| w.to_string())
                .ok_or("person")
        };
        match words.as_slice() {
            ["pair-show"] => Ok(Self::PairShow),
            ["peers"] => Ok(Self::Peers),
            ["card"] => Ok(Self::Card),
            ["pooled"] => Ok(Self::Pooled),
            ["pool", gateway, boxes @ ..] => Ok(Self::Pool {
                gateway: Listed::gateway(gateway)?,
                boxes: Listed::parse(boxes)?,
            }),
            ["pair-type", url, code] => Ok(Self::PairType {
                url: (*url).into(),
                code: (*code).into(),
            }),
            ["write", p, key, path, body] => Ok(Self::Write {
                session: Open::parse(person(p)?, key, path)?,
                body: Hex::decode(body).ok_or("body")?,
            }),
            ["read", p, key, path] => Ok(Self::Read {
                session: Open::parse(person(p)?, key, path)?,
            }),
            ["push", p, to] => Ok(Self::Push {
                person: person(p)?,
                to: to
                    .split(',')
                    .filter(|b| !b.is_empty())
                    .map(Into::into)
                    .collect(),
            }),
            ["signed-in", p, at] => Ok(Self::SignedIn {
                person: person(p)?,
                at: (*at).into(),
            }),
            ["end", p] => Ok(Self::End { person: person(p)? }),
            ["say", topic, body] => Ok(Self::Say {
                topic: person(topic)?,
                body: Hex::decode(body).ok_or("body")?,
            }),
            ["hear", topic] => Ok(Self::Hear {
                topic: person(topic)?,
            }),
            ["share", p, key] => Ok(Self::Share {
                session: Open::whole(person(p)?, key)?,
            }),
            ["list", p, key, "/"] => Ok(Self::List {
                session: Open::whole(person(p)?, key)?,
            }),
            ["list", p, key, path] => Ok(Self::List {
                session: Open::parse(person(p)?, key, path)?,
            }),
            _ => Err("unknown command"),
        }
    }
}

impl Open {
    /// A whole folder rather than one path in it.
    fn whole(person: String, key: &str) -> Result<Self, &'static str> {
        Ok(Self {
            person,
            key: Hex::key(key).ok_or("key")?,
            path: Vec::new(),
        })
    }

    fn parse(person: String, key: &str, path: &str) -> Result<Self, &'static str> {
        let path: Vec<String> = path
            .split('/')
            .filter(|p| !p.is_empty())
            .map(Into::into)
            .collect();
        if path.is_empty() || path.iter().any(|p| p == "." || p == "..") {
            return Err("path");
        }
        Ok(Self {
            person,
            key: Hex::key(key).ok_or("key")?,
            path,
        })
    }
}

#[cfg(test)]
mod tests;
