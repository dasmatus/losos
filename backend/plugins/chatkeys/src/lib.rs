//! The chatkeys plugin: `/api/chat/keys`, each person's LosOS Chat
//! secret storage key, sealed in their own browser with a passkey (the
//! WebAuthn PRF extension). The box keeps the ciphertext in
//! `chat-keys/<name>.json`, one seal per passkey, and cannot open it. Only the signed-in person
//! reads or changes their own; the spare key and the edge are refused.
#![no_std]

extern crate alloc;
#[cfg(test)]
extern crate std;

use alloc::string::{String, ToString};
use alloc::{format, vec::Vec};

pub mod book;
pub mod seal;
#[cfg(test)]
mod tests;

use book::{Book, Store};
use losos_plugin::{fs, Config, Fs, Lock, Plugin, Principal, Request, Response};
use seal::Invalid;

/// `chat-keys/`, one file per person.
pub struct FileStore {
    dir: String,
}

impl FileStore {
    fn from_config() -> Self {
        FileStore {
            dir: Config::get_or("keysDir", "/var/lib/losos/chat-keys"),
        }
    }

    /// The person's file; the name has passed [`Keys::person`].
    fn file(&self, name: &str) -> String {
        Fs::join(&self.dir, &format!("{name}.json"))
    }
}

impl Store for FileStore {
    fn load(&mut self, name: &str) -> anyhow::Result<Book> {
        if !Fs::exists(&self.dir)? {
            return Ok(Book::default());
        }
        match Fs::read_optional(&self.file(name))? {
            Some(bytes) => Ok(serde_json::from_slice(&bytes)?),
            None => Ok(Book::default()),
        }
    }

    fn save(&mut self, name: &str, book: &Book) -> anyhow::Result<()> {
        Fs::create_dir(&self.dir, Some(0o700))?;
        let bytes = serde_json::to_vec(book)?;
        Fs::write(&self.file(name), &bytes, fs::WriteOptions::secret())?;
        Ok(())
    }

    fn remove(&mut self, name: &str) -> anyhow::Result<bool> {
        let path = self.file(name);
        let had = Fs::exists(&self.dir)? && Fs::exists(&path)?;
        if had {
            Fs::remove_if_present(&path)?;
        }
        Ok(had)
    }
}

/// The plugin.
pub struct Keys;

impl Keys {
    /// The sign-in name of the person calling, or `None` for anyone else:
    /// a person's keys are theirs, not the spare key's or an admin's.
    #[must_use]
    pub fn person(principal: &Principal) -> Option<&str> {
        match principal {
            Principal::Person(person) if Keys::is_name(&person.name) => Some(&person.name),
            _ => None,
        }
    }

    /// A sign-in name as `backend/src/people.rs` keeps them, checked again
    /// because it becomes a file name.
    #[must_use]
    pub fn is_name(name: &str) -> bool {
        name.len() <= 64
            && name
                .chars()
                .next()
                .is_some_and(|first| first.is_ascii_lowercase())
            && name.chars().all(|letter| {
                letter.is_ascii_lowercase()
                    || letter.is_ascii_digit()
                    || matches!(letter, '.' | '-' | '_')
            })
    }

    /// One route, against any store.
    pub fn answer(store: &mut dyn Store, req: &Request) -> Response {
        let Some(name) = Keys::person(&req.caller.principal) else {
            return Response::error(403, "only the person themselves keeps their chat keys");
        };
        let done = match req.method.as_str() {
            "GET" => Book::get(store, name),
            "PUT" => Book::save(store, name, &req.body),
            "DELETE" => Book::forget(store, name),
            _ => return Response::error(404, "not found"),
        };
        match done {
            Ok(value) => Response::ok(&value),
            Err(error) => Keys::refused(&error),
        }
    }

    /// A 400 for an [`Invalid`] body, else a 500 whose detail is logged.
    fn refused(error: &anyhow::Error) -> Response {
        match error.downcast_ref::<Invalid>() {
            Some(why) => Response::error(400, &why.to_string()),
            None => Response::failed(error),
        }
    }
}

impl Plugin for Keys {
    fn handle(req: Request) -> Response {
        match Lock::acquire("chatkeys") {
            Ok(_guard) => Keys::answer(&mut FileStore::from_config(), &req),
            Err(error) => Response::failed(&error),
        }
    }
}

losos_plugin::export!(Keys);
