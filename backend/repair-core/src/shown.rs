//! What OpenCode may read of a service: a new document made of the few
//! settings a repair needs, with every value hidden that is not known to be
//! harmless. Comments, labels, titles, files and names never get into it.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::{json, Map, Value};

use super::compose_env::ComposeEnv;
use super::safe_value::SafeValue;
use super::setting::{Mounted, Words};
use super::{Kind, Veil};

/// The document, and what it hides.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Shown {
    document: Value,
    veil: Veil,
}

impl Shown {
    /// The document for `compose`. `private` holds words that must not leave
    /// the box whatever they are in: the app's name and title.
    #[must_use]
    pub fn of(kind: Kind, compose: &Value, private: &[&str]) -> Self {
        let mut veil = Veil::default();
        let services = compose.get("services").and_then(Value::as_object);
        for name in services.into_iter().flat_map(Map::keys) {
            veil.alias("service", name);
        }
        let mut shown = Map::new();
        for (name, service) in services.into_iter().flatten() {
            let alias = veil.alias("service", name);
            shown.insert(alias, Self::service(kind, service, &mut veil));
        }
        for word in private.iter().filter(|word| word.chars().count() > 2) {
            if veil.service(word).is_none() {
                veil.hide(word, "a name");
            }
        }
        let mut document = json!({ "services": shown });
        if let Some(port) = compose.pointer("/x-losos/port").and_then(Self::port) {
            document["port"] = json!(port);
        }
        document["hidden"] = veil.hints();
        Self { document, veil }
    }

    fn service(kind: Kind, service: &Value, veil: &mut Veil) -> Value {
        let mut out = Map::new();
        if let Some(image) = service.get("image").and_then(Value::as_str) {
            out.insert("image".into(), json!(image));
        }
        let mut values = SafeValue::new(veil);
        let mut environment = Map::new();
        for (name, value) in ComposeEnv::of(service).pairs() {
            let value = values.of(&name, &value);
            environment.insert(name, json!(value));
        }
        out.insert("environment".into(), Value::Object(environment));
        for key in ["entrypoint", "command"] {
            if let Some(line) = service.get(key).filter(|line| !line.is_null()) {
                out.insert(key.into(), Self::words(line, &mut values));
            }
        }
        if let Some(test) = service.pointer("/healthcheck/test") {
            out.insert("healthcheck".into(), Self::words(test, &mut values));
        }
        let ports: Vec<u16> = service
            .get("ports")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Self::container_port)
            .collect();
        out.insert("ports".into(), json!(ports));
        if kind.reach().volumes() {
            out.insert("volumes".into(), Self::volumes(service, veil));
        }
        Value::Object(out)
    }

    fn words(line: &Value, values: &mut SafeValue<'_>) -> Value {
        let Some(words) = Words::of(line) else {
            return json!("a shell line that is not shown and cannot be changed");
        };
        let mut before = String::new();
        let mut shown = Vec::new();
        for word in words {
            shown.push(values.word(&before, &word));
            before = word;
        }
        json!(shown)
    }

    fn volumes(service: &Value, veil: &mut Veil) -> Value {
        let mounts: Vec<Value> = Mounted::all(service)
            .iter()
            .map(|mount| {
                let volume = veil.alias("volume", mount.volume());
                json!({ "volume": volume, "path": SafeValue::new(veil).path(mount.path()) })
            })
            .collect();
        json!(mounts)
    }

    fn port(value: &Value) -> Option<u16> {
        match value {
            Value::Number(number) => number.as_u64().and_then(|port| port.try_into().ok()),
            Value::String(text) => text.trim().parse().ok(),
            _ => None,
        }
    }

    /// The port inside the container, the only half a repair needs.
    fn container_port(entry: &Value) -> Option<u16> {
        match entry {
            Value::Object(fields) => fields.get("target").and_then(Self::port),
            Value::String(text) => {
                let spec = text.split('/').next().unwrap_or_default().to_string();
                spec.rsplit(':').next()?.trim().parse().ok()
            }
            other => Self::port(other),
        }
    }
}
