//! Installing a server, once a page asks for it, and keeping it at the
//! version Mason names.

use crate::{Download, Kept, Server, Shelf};
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use losos_plugin::{Config, Fs, Jobs, Lock, Log, Response};
use losos_states::State;
use serde_json::json;

pub struct Work;

impl Work {
    /// Starts installing `name`, unless it is there or on its way.
    #[must_use]
    pub fn ask(name: &str) -> Response {
        let Some(server) = Server::read(name) else {
            return Response::error(409, "that server has no build that runs in a browser");
        };
        let state = Lock::with("mason", || match Shelf::of(server) {
            Some(kept) if kept.state() != State::Failed => kept.state(),
            _ => {
                Self::start(server, Kept::started(server));
                State::Running
            }
        });
        match state {
            Ok(state) => Response::json(202, &json!({ "state": state.as_str() })),
            Err(why) => Response::failed(&why),
        }
    }

    /// Writes down that a server is on its way and fetches it in the
    /// background. The caller holds the lock.
    fn start(server: Server, kept: Kept) {
        let started = Shelf::put(kept.with_state(State::Running));
        let started = started.and_then(|()| Jobs::spawn("install", server.name().as_bytes()));
        if let Err(why) = started {
            Self::fail(server, &why.to_string());
        }
    }

    fn fail(server: Server, why: &str) {
        Log::warn(&format!("{} was not installed: {why}", server.name()));
        let kept = Shelf::of(server).unwrap_or_else(|| Kept::started(server));
        // An older version that is there goes on being used.
        let state = if kept.file().is_some() {
            State::Done
        } else {
            State::Failed
        };
        let _written = Shelf::put(kept.with_state(state).with_message(Some(why.into())));
    }

    /// After a restart of lososd, which ends its jobs.
    pub fn resume() {
        Self::again(|kept| kept.state() == State::Running);
    }

    /// Once a day, for the servers somebody uses.
    pub fn update() {
        Self::again(|kept| kept.file().is_some());
    }

    fn again(which: fn(&Kept) -> bool) {
        let started = Lock::with("mason", || {
            for server in Server::all() {
                if let Some(kept) = Shelf::of(server).filter(which) {
                    Self::start(server, kept);
                }
            }
        });
        if let Err(why) = started {
            Log::warn(&format!("the language servers were not looked at: {why}"));
        }
    }

    /// The job: finds out what version Mason names, and fetches it.
    pub fn install(server: Server) {
        let before = Shelf::of(server).unwrap_or_else(|| Kept::started(server));
        let found = Self::fetch(server, before.version().as_deref());
        let written = Lock::with("mason", || match found {
            Ok(Some((version, package))) => match Shelf::keep(server, &version, &package) {
                Ok(file) => {
                    let kept = Kept::started(server)
                        .with_state(State::Done)
                        .with_version(Some(version))
                        .with_file(Some(file.clone()));
                    if Shelf::put(kept).is_ok() {
                        let old = before.file().iter().filter(|old| **old != file);
                        old.for_each(|old| Shelf::drop(old));
                    }
                }
                Err(why) => Self::fail(server, &why.to_string()),
            },
            Ok(None) => {
                let same = before.clone().with_state(State::Done).with_message(None);
                let _written = Shelf::put(same);
            }
            Err(why) => Self::fail(server, &why),
        });
        if let Err(why) = written {
            Log::warn(&format!("{} was not written down: {why}", server.name()));
        }
    }

    /// The package and its version, or `None` when it is `have` already.
    fn fetch(server: Server, have: Option<&str>) -> Result<Option<(String, Vec<u8>)>, String> {
        if server == Server::RustAnalyzer {
            return Self::ours(have);
        }
        let registry = Download::registry()?;
        Shelf::keep_registry(&registry).map_err(|why| why.to_string())?;
        let package = registry.package(server.name());
        let from = package.and_then(|package| server.from_npm(package));
        let (name, version) = from.ok_or("Mason's registry no longer has this server")?;
        if have == Some(version.as_str()) {
            return Ok(None);
        }
        let package = Download::npm(name, &version)?;
        Ok(Some((version, package)))
    }

    /// rust-analyzer comes with LosOS: a folder with it and its version.
    fn ours(have: Option<&str>) -> Result<Option<(String, Vec<u8>)>, String> {
        let folder = Config::get("rustAnalyzer").ok_or("this box came without rust-analyzer")?;
        let read =
            |name: &str| Fs::read(&format!("{folder}/{name}")).map_err(|why| why.to_string());
        let version = String::from_utf8_lossy(&read("version")?)
            .trim()
            .to_string();
        if have == Some(version.as_str()) {
            return Ok(None);
        }
        Ok(Some((version, read("rust-analyzer.tgz")?)))
    }
}
