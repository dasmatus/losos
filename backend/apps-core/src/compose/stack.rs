//! An app's project as the stack file `docker stack deploy` takes.
//!
//! Swarm's secrets and configs cannot change once made, so each, like the
//! folder of files a service mounts, is named by the hash of what it holds.
//! Swarm then replaces just the services whose files changed.

use super::{content_hash::ContentHash, Project, StackPlace};
use crate::apps::{Refusal, RunAs};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    format,
    string::String,
    vec::Vec,
};
use serde_json::{json, Map, Value};

mod image;
mod service;
mod shipped;
pub use image::Image;
use service::Service;
pub use shipped::{AppFolder, Shipped};

/// What `docker stack deploy` and the script around it need.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get)]
pub struct Stack {
    /// The stack file: Compose v3, as JSON.
    doc: Value,
    /// What each secret and config holds, by its file name in root's folder.
    shares: BTreeMap<String, Vec<u8>>,
    /// The folders of mounted files: each one's name, and the paths of the
    /// app it holds. A service that mounts files has one of its own.
    folders: BTreeMap<String, BTreeSet<String>>,
    /// Every image to have before the start.
    images: BTreeSet<Image>,
}

impl Stack {
    /// The most bytes Swarm keeps in one secret and in one config.
    fn limit(kind: &str) -> usize {
        if kind == "secrets" {
            500 * 1024
        } else {
            1000 * 1024
        }
    }

    /// Make the stack of `project`, reading the app's files from `source`.
    ///
    /// # Errors
    /// A file that cannot be read, or a secret or config Swarm cannot hold.
    pub fn build<Folder: AppFolder>(
        project: &Project,
        run_as: RunAs,
        release: &str,
        source: Option<&Folder>,
    ) -> Result<Self, Refusal> {
        let shipped = Shipped::new(source);
        let mut stack = Self {
            doc: Value::Null,
            shares: BTreeMap::new(),
            folders: BTreeMap::new(),
            images: BTreeSet::new(),
        };
        let mut doc = Map::new();
        for kind in ["secrets", "configs"] {
            let shares = stack.shares_of(project, kind, &shipped, release)?;
            if !shares.is_empty() {
                doc.insert(kind.into(), Value::Object(shares));
            }
        }
        let home = StackPlace::of(release).mounted(run_as);
        let mut services = Map::new();
        for (name, shaped) in project.compose()["services"]
            .as_object()
            .into_iter()
            .flatten()
        {
            let mounted = Service::mounted(shaped);
            let folder = shipped.version(&mounted)?.unwrap_or_default();
            let files = format!("{home}/{folder}");
            let service = Service::build()
                .name(name)
                .shaped(shaped)
                .uid(run_as.uid())
                .files(&files)
                .listens(project.listeners().contains(name))
                .done();
            stack.images.insert(Image::of(shaped));
            services.insert(name.clone(), service.stacked(&shipped)?);
            if !folder.is_empty() {
                stack.folders.entry(folder).or_default().extend(mounted);
            }
        }
        doc.insert("services".into(), Value::Object(services));
        doc.insert(
            "networks".into(),
            json!({ "host": { "external": true, "name": "host" } }),
        );
        stack.doc = Self::literal(Value::Object(doc));
        Ok(stack)
    }

    /// The stack's `secrets` or `configs`, each named by what it holds.
    fn shares_of<Folder: AppFolder>(
        &mut self,
        project: &Project,
        kind: &str,
        shipped: &Shipped<Folder>,
        release: &str,
    ) -> Result<Map<String, Value>, Refusal> {
        let place = StackPlace::of(release);
        let mut shares = Map::new();
        for (name, file) in project.compose()[kind].as_object().into_iter().flatten() {
            let bytes = shipped.read(file.as_str().unwrap_or_default())?;
            let what = kind.trim_end_matches('s');
            if bytes.is_empty() {
                return Refusal::because(format!("The {what} {name} is an empty file."));
            }
            if bytes.len() > Self::limit(kind) {
                return Refusal::because(format!(
                    "The {what} {name} is larger than the {} KB one may be. Mount it as a file \
                     instead.",
                    Self::limit(kind) / 1024
                ));
            }
            let hash = ContentHash::of(&bytes);
            let held = format!("{what}-{}", hash.short());
            // Swarm's names are at most 64 characters, which leaves one for
            // the kind beside the stack's name and the hash.
            let known = format!("{}-{}-{}", place.name(), &what[..1], hash.short());
            shares.insert(
                name.clone(),
                json!({ "name": known, "file": format!("./{held}") }),
            );
            self.shares.insert(held, bytes);
        }
        Ok(shares)
    }

    /// `docker stack deploy` reads `$NAME` in a value as a variable of its
    /// shell. An app's text arrives as it was sent, so every `$` is doubled.
    fn literal(value: Value) -> Value {
        match value {
            Value::String(text) => Value::String(text.replace('$', "$$")),
            Value::Array(list) => Value::Array(list.into_iter().map(Self::literal).collect()),
            Value::Object(fields) => Value::Object(
                fields
                    .into_iter()
                    .map(|(key, value)| (key, Self::literal(value)))
                    .collect(),
            ),
            other => other,
        }
    }
}

#[cfg(test)]
mod tests;
