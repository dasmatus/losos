//! Mason's registry: one list of every package, published each day.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};
use serde_json::{json, Value};

/// One language server of the registry.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get)]
pub struct Package {
    name: String,
    languages: Vec<String>,
    version: String,
    /// The packages installed beside it, as `name@version`.
    extra: Vec<String>,
}

impl Package {
    fn read(entry: &Value) -> Option<Package> {
        let source = &entry["source"];
        // `pkg:npm/typescript-language-server@6.1.0`; a `?` or `#` may follow.
        let (_, version) = source["id"].as_str()?.rsplit_once('@')?;
        Some(Package {
            name: entry["name"].as_str()?.into(),
            languages: Self::words(&entry["languages"]),
            version: version.split(['?', '#']).next()?.into(),
            extra: Self::words(&source["extra_packages"]),
        })
    }

    fn words(list: &Value) -> Vec<String> {
        let list = list.as_array().into_iter().flatten();
        list.filter_map(Value::as_str).map(Into::into).collect()
    }

    fn kept(&self) -> Value {
        json!({
            "name": self.name,
            "languages": self.languages,
            "categories": ["LSP"],
            "source": {
                "id": alloc::format!("@{}", self.version),
                "extra_packages": self.extra,
            },
        })
    }
}

/// The language servers of one release of it.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get)]
pub struct Registry {
    release: String,
    packages: Vec<Package>,
}

impl Registry {
    /// Reads `registry.json`, whole or as [`Registry::kept`] wrote it.
    #[must_use]
    pub fn read(release: &str, bytes: &[u8]) -> Option<Registry> {
        let entries: Vec<Value> = serde_json::from_slice(bytes).ok()?;
        let is_server = |entry: &&Value| {
            let kinds = entry["categories"].as_array().into_iter().flatten();
            kinds.into_iter().any(|kind| kind == "LSP")
        };
        let servers = entries.iter().filter(is_server);
        Some(Registry {
            release: release.into(),
            packages: servers.filter_map(Package::read).collect(),
        })
    }

    #[must_use]
    pub fn package(&self, name: &str) -> Option<&Package> {
        self.packages.iter().find(|package| package.name == name)
    }

    /// What is kept of it, a tenth of the whole.
    #[must_use]
    pub fn kept(&self) -> Vec<u8> {
        let packages: Vec<Value> = self.packages.iter().map(Package::kept).collect();
        Value::from(packages).to_string().into_bytes()
    }
}

#[cfg(test)]
mod tests;
