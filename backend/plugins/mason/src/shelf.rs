//! What is kept: each server's package as one `.tgz`, and `index.json`, which
//! says what is there. nginx serves both to the browser (`modules/mason.nix`).

use crate::{Registry, Server};
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use losos_plugin::{fs::WriteOptions, Config, Fs, Result};
use losos_states::State;
use serde_json::{json, Value};

/// How one server stands.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(
    get(name, version, file, message),
    copy(state),
    with(state, version, file, message)
)]
pub struct Kept {
    name: String,
    /// Running while it is fetched, then done or failed.
    state: State,
    version: Option<String>,
    /// The name of its package, which stays while a newer one is fetched.
    file: Option<String>,
    /// Why it is not there.
    message: Option<String>,
}

impl Kept {
    #[must_use]
    pub fn started(server: Server) -> Kept {
        Kept {
            name: server.name().into(),
            state: State::Running,
            version: None,
            file: None,
            message: None,
        }
    }

    fn read(entry: &Value) -> Option<Kept> {
        let text = |key: &str| entry[key].as_str().map(String::from);
        Some(Kept {
            name: text("name")?,
            state: State::read(&text("state")?),
            version: text("version"),
            file: text("file"),
            message: text("message"),
        })
    }

    fn json(&self) -> Value {
        json!({
            "name": self.name,
            "state": self.state.as_str(),
            "version": self.version,
            "file": self.file,
            "message": self.message,
        })
    }
}

pub struct Shelf;

impl Shelf {
    fn path(name: &str) -> String {
        format!(
            "{}/{name}",
            Config::get_or("folder", "/var/lib/losos-mason")
        )
    }

    #[must_use]
    pub fn list() -> Vec<Kept> {
        let text = Fs::read_string_optional(&Self::path("servers/index.json"));
        text.ok()
            .flatten()
            .map(|text| Self::read(&text))
            .unwrap_or_default()
    }

    #[must_use]
    pub fn read(text: &str) -> Vec<Kept> {
        let whole: Value = serde_json::from_str(text).unwrap_or_default();
        let entries = whole["servers"].as_array().into_iter().flatten();
        entries.filter_map(Kept::read).collect()
    }

    #[must_use]
    pub fn write(kept: &[Kept]) -> String {
        json!({ "servers": kept.iter().map(Kept::json).collect::<Vec<_>>() }).to_string()
    }

    #[must_use]
    pub fn of(server: Server) -> Option<Kept> {
        Self::list()
            .into_iter()
            .find(|kept| kept.name == server.name())
    }

    /// Writes how one server stands, in its place. The caller holds
    /// the lock.
    /// # Errors
    /// What the host refused or could not do.
    pub fn put(kept: Kept) -> Result<()> {
        let mut all = Self::list();
        all.retain(|other| other.name != kept.name);
        all.push(kept);
        let text = Self::write(&all);
        Fs::write(
            &Self::path("servers/index.json"),
            text.as_bytes(),
            WriteOptions::public(),
        )
    }

    /// Keeps a package, and says under what name.
    ///
    /// # Errors
    ///
    /// What the host refused or could not do.
    pub fn keep(server: Server, version: &str, package: &[u8]) -> Result<String> {
        let safe = |letter: char| {
            if letter.is_ascii_alphanumeric() || letter == '.' {
                letter
            } else {
                '-'
            }
        };
        let version: String = version.chars().map(safe).collect();
        let file = format!("{}-{version}.tgz", server.name());
        Fs::write(
            &Self::path(&format!("servers/{file}")),
            package,
            WriteOptions::public(),
        )?;
        Ok(file)
    }

    pub fn drop(file: &str) {
        let _gone = Fs::remove_if_present(&Self::path(&format!("servers/{file}")));
    }

    /// The registry as it was read last.
    #[must_use]
    pub fn registry() -> Option<Registry> {
        let release = Fs::read_string_optional(&Self::path("release")).ok()??;
        let packages = Fs::read_optional(&Self::path("registry.json")).ok()??;
        Registry::read(release.trim(), &packages)
    }

    /// # Errors
    ///
    /// What the host refused or could not do.
    pub fn keep_registry(registry: &Registry) -> Result<()> {
        let options = WriteOptions::public;
        Fs::write(&Self::path("registry.json"), &registry.kept(), options())?;
        let release = registry.release().to_string();
        Fs::write(&Self::path("release"), release.as_bytes(), options())
    }
}

#[cfg(test)]
mod tests;
