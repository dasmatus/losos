//! Where the services keep their data. What the owner has stays in its
//! volume; a folder of somebody else's computer becomes a new one.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{json, Map, Value};

use super::unfit::Unfit;

/// The volumes of the file that is being made.
#[derive(Default)]
pub(crate) struct VolumeNames {
    /// What the project calls a volume or a folder, and its name here.
    known: Vec<(String, String)>,
    names: Vec<String>,
}

/// One entry of `volumes`.
struct Entry<'a> {
    source: &'a str,
    target: &'a str,
    options: &'a str,
}

impl<'a> Entry<'a> {
    fn read(entry: &'a Value) -> Option<Self> {
        if let Some(text) = entry.as_str() {
            let parts: Vec<&str> = text.split(':').collect();
            return match parts.as_slice() {
                [target] => Some(("", *target, "")),
                [source, target] => Some((*source, *target, "")),
                [source, target, options] => Some((*source, *target, *options)),
                _ => None,
            }
            .map(|(source, target, options)| Self {
                source,
                target,
                options,
            });
        }
        let field = |key: &str| entry.get(key).and_then(Value::as_str);
        Some(Self {
            source: field("source").unwrap_or_default(),
            target: field("target")?,
            options: "",
        })
    }

    fn is_named(&self) -> bool {
        self.source
            .starts_with(|first: char| first.is_ascii_alphanumeric())
            && !self.source.contains(['/', '\\', ' '])
    }

    /// The clock of the computer, which every container here has already.
    fn is_clock(&self) -> bool {
        matches!(self.target, "/etc/localtime" | "/etc/timezone")
    }

    fn is_of_the_system(&self) -> bool {
        let system = ["/dev", "/proc", "/sys", "/run", "/var/run", "/boot", "/etc"];
        let is_in = |path: &str| {
            system
                .iter()
                .any(|dir| path == *dir || path.starts_with(&format!("{dir}/")))
        };
        is_in(self.source) || self.source == "/" || self.target.contains(".sock")
    }

    /// A file of the project, which an empty folder cannot stand for.
    fn is_file(&self) -> bool {
        let has_ending = |path: &str| {
            let name = path.trim_end_matches('/').rsplit('/').next();
            name.and_then(|name| name.trim_start_matches('.').rsplit_once('.'))
                .is_some_and(|(_, end)| end.chars().all(|one| one.is_ascii_alphabetic()))
        };
        has_ending(self.target)
    }
}

impl VolumeNames {
    /// The volumes the owner's file defines already.
    pub(crate) fn of(ours: &Value) -> Self {
        let volumes = ours.get("volumes").and_then(Value::as_object);
        Self {
            known: Vec::new(),
            names: volumes.into_iter().flat_map(Map::keys).cloned().collect(),
        }
    }

    /// The mounts of one service: the project's, with the owner's volume
    /// where both have the same folder, and the owner's other ones.
    pub(crate) fn mounts(&mut self, theirs: &Value, ours: &Value) -> Result<Vec<Value>, Unfit> {
        let list = |service: &'_ Value| -> Vec<Value> {
            let all = service.get("volumes").and_then(Value::as_array);
            all.cloned().unwrap_or_default()
        };
        let own = list(ours);
        let is_at = |entry: &Value, target: &str| {
            Entry::read(entry).is_some_and(|entry| entry.target.trim_end_matches('/') == target)
        };
        let mut mounts = own.clone();
        for entry in &list(theirs) {
            let entry = Entry::read(entry).ok_or(Unfit::Shape)?;
            let target = entry.target.trim_end_matches('/');
            if entry.is_clock() {
                continue;
            }
            if entry.is_of_the_system() || !target.starts_with('/') {
                return Err(Unfit::Rights);
            }
            if let Some(mine) = own.iter().find(|one| is_at(one, target)) {
                let name = Entry::read(mine).map(|mine| mine.source.to_owned());
                self.known
                    .extend(name.map(|name| (entry.source.to_owned(), name)));
                continue;
            }
            if !entry.is_named() && entry.is_file() {
                return Err(Unfit::File);
            }
            let name = self.name(&entry, target);
            let read_only = entry.options.split(',').any(|one| one == "ro");
            let options = if read_only { ":ro" } else { "" };
            mounts.push(json!(format!("{name}:{target}{options}")));
        }
        Ok(mounts)
    }

    /// The same source is the same volume in every service.
    fn name(&mut self, entry: &Entry<'_>, target: &str) -> String {
        let known = self.known.iter().find(|(one, _)| one == entry.source);
        if let Some((_, name)) = known.filter(|_| !entry.source.is_empty()) {
            return name.clone();
        }
        let wanted = if entry.is_named() {
            entry.source
        } else {
            target
        };
        let plain: String = wanted
            .trim_matches('/')
            .chars()
            .map(|one| {
                if one.is_ascii_alphanumeric() {
                    one.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect();
        let plain = plain.trim_matches('-');
        let plain = if plain.is_empty() { "files" } else { plain };
        let mut name = plain.to_owned();
        let mut number = 2;
        while self.names.contains(&name) {
            name = format!("{plain}-{number}");
            number += 1;
        }
        self.names.push(name.clone());
        self.known.push((entry.source.to_owned(), name.clone()));
        name
    }

    /// The file's top-level `volumes`: the owner's as they are.
    pub(crate) fn defined(&self, ours: &Value) -> Value {
        let own = ours.get("volumes").and_then(Value::as_object);
        let mut all = own.cloned().unwrap_or_default();
        for name in &self.names {
            all.entry(name.clone()).or_insert(json!({}));
        }
        Value::Object(all)
    }
}
