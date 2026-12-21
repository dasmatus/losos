//! The control socket only lososd (root) opens: one line in, one line
//! out, words split by tabs. A reply is `ok` and its words, or `error`
//! and a reason. Keys arrive here only for a session and are never kept.
//!
//!   pair-show                          -> ok <code>
//!   pair-type <url> <code>             -> ok <box>
//!   write <person> <key> <path> <hex>  -> ok <root>     (home box)
//!   read <person> <key> <path>         -> ok <hex>      (fetches lazily)
//!   push <person> <box>[,<box>...]     -> ok            (home under load)
//!   signed-in <person> <box>           -> ok <dropped>  (home)
//!   end <person>                       -> ok            (candidate)
//!   share <folder> <key>               -> ok <root>     (every paired box)
//!   list <folder> <key> <path or />    -> ok <name>,... (a shared folder)
//!   peers                              -> ok <box> <url> <key>... (triples)
//!
//! A shared folder ([`crate::shared`]) takes `write` and `read` too.

use crate::hex::Hex;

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
    Peers,
}

/// A person's hive opened for one request: their id, key and a path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    pub person: String,
    pub key: [u8; 32],
    pub path: Vec<String>,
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
mod tests {
    use super::Command;

    #[test]
    fn lines_become_commands() {
        assert_eq!(Command::parse("pair-show\n"), Ok(Command::PairShow));
        assert_eq!(Command::parse("peers\n"), Ok(Command::Peers));
        let key = "00".repeat(32);
        let Ok(Command::Read { session }) = Command::parse(&format!("read\tab12\t{key}\ta/b.md"))
        else {
            panic!("read")
        };
        assert_eq!(session.path, ["a", "b.md"]);
        assert_eq!(
            Command::parse("push\tab12\tb.local,c.local"),
            Ok(Command::Push {
                person: "ab12".into(),
                to: vec!["b.local".into(), "c.local".into()]
            })
        );
    }

    #[test]
    fn bad_lines_are_refused() {
        let key = "00".repeat(32);
        assert!(Command::parse(&format!("read\t../x\t{key}\ta")).is_err());
        assert!(Command::parse(&format!("read\tab\t{key}\t../etc")).is_err());
        assert!(Command::parse("read\tab\tzz\ta").is_err());
        assert!(Command::parse("rm\t-rf").is_err());
        assert!(Command::parse(&format!("list\tab\t{key}\t../x")).is_err());
        let Ok(Command::List { session }) = Command::parse(&format!("list\tab\t{key}\t/")) else {
            panic!("list")
        };
        assert_eq!(session.path, [] as [std::string::String; 0]);
    }
}
