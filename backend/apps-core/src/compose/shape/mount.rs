//! One `volumes` entry of a service, read from either of Compose's forms and
//! put where the box allows it.

use super::super::shipped_path::ShippedPath;
use super::Shaper;
use crate::apps::Refusal;
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use serde_json::{json, Map, Value};

/// What a mount asks for. An empty kind is the short form, which says with
/// the source alone whether it is a path or a volume.
pub(super) struct Mount {
    kind: String,
    source: String,
    target: String,
    read_only: bool,
}

impl Mount {
    pub(super) fn read(service: &str, entry: &Value) -> Result<Self, Refusal> {
        match entry {
            Value::String(text) => Self::short(service, text),
            Value::Object(fields) => Ok(Self::long(fields)),
            _ => Refusal::because(format!(
                "The service {service} lists its volumes strangely."
            )),
        }
    }

    fn short(service: &str, text: &str) -> Result<Self, Refusal> {
        let parts: Vec<&str> = text.split(':').collect();
        let (kind, source, target, options) = match parts.as_slice() {
            [target] => ("volume", "", *target, ""),
            [source, target] => ("", *source, *target, ""),
            [source, target, options] => ("", *source, *target, *options),
            _ => {
                return Refusal::because(format!(
                    "The service {service} has a strange volume ({text})."
                ))
            }
        };
        Ok(Self {
            kind: kind.to_string(),
            source: source.to_string(),
            target: target.to_string(),
            read_only: options.split(',').any(|option| option == "ro"),
        })
    }

    fn long(fields: &Map<String, Value>) -> Self {
        let text = |key: &str| fields.get(key).and_then(Value::as_str);
        Self {
            kind: text("type").unwrap_or("volume").to_string(),
            source: text("source").unwrap_or_default().to_string(),
            target: text("target").unwrap_or_default().to_string(),
            read_only: fields
                .get("read_only")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        }
    }

    /// The long-form mount the box allows, with the folder a named volume
    /// becomes noted in `shaper`.
    pub(super) fn placed(&self, service: &str, shaper: &mut Shaper) -> Result<Value, Refusal> {
        let Self {
            kind,
            source,
            target,
            read_only,
        } = self;
        if !target.starts_with('/') {
            return Refusal::because(format!(
                "The service {service} mounts a volume at a strange place ({target})."
            ));
        }
        if kind == "tmpfs" {
            return Ok(json!({ "type": "tmpfs", "target": target }));
        }
        // An anonymous volume lives in the account's image store and goes with
        // the container.
        if source.is_empty() {
            if kind == "bind" {
                return Refusal::because(format!(
                    "The service {service} binds nothing at {target}."
                ));
            }
            return Ok(json!({ "type": "volume", "target": target }));
        }
        if kind == "bind" || (kind.is_empty() && source.starts_with(['.', '/', '~'])) {
            return self.shipped(service, shaper.shipped_files);
        }
        if kind != "volume" && !kind.is_empty() {
            return Refusal::because(format!(
                "The service {service} asks for a {kind} volume, which apps on this box cannot have."
            ));
        }
        if !shaper.named.contains(source) {
            return Refusal::because(format!(
                "The service {service} mounts the volume {source}, which the compose file does not define."
            ));
        }
        let path = format!("{}/{source}", shaper.root);
        shaper.dirs.push(path.clone());
        Ok(json!({ "type": "bind", "source": path, "target": target, "read_only": read_only }))
    }

    /// A mount of files the app ships. Where they are on the box is the
    /// stack's to say. They are one version of the app, so nothing may write
    /// to them.
    fn shipped(&self, service: &str, files: &[String]) -> Result<Value, Refusal> {
        let Self { source, target, .. } = self;
        let Some(path) = ShippedPath::relative(source) else {
            return Refusal::because(format!(
                "The service {service} asks for the box's own folder {source}, which apps on \
                 this box cannot have. Use a named volume for its data."
            ));
        };
        if !ShippedPath::is_shipped(&path, files) {
            return Refusal::because(format!(
                "The service {service} mounts {source}, which the app does not ship."
            ));
        }
        Ok(json!({
            "type": "shipped", "source": path, "target": target, "read_only": true,
        }))
    }
}
