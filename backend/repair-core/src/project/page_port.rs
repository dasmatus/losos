//! The port of the page. The containers share the box's ports, so the port
//! a project's program listens on has to be free, or to be moved.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::Value;

/// One port moved to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PagePort {
    from: u16,
    to: u16,
}

impl PagePort {
    pub(crate) fn moved(from: u16, to: u16) -> Self {
        Self { from, to }
    }

    /// The TCP ports `service` listens on, from `ports` and `expose`.
    pub(crate) fn listed(service: &Value) -> Vec<u16> {
        ["ports", "expose"]
            .iter()
            .filter_map(|key| service.get(*key)?.as_array())
            .flatten()
            .filter_map(Self::entry)
            .collect()
    }

    fn entry(entry: &Value) -> Option<u16> {
        match entry {
            Value::Number(number) => u16::try_from(number.as_u64()?).ok(),
            Value::String(text) => {
                let (ports, protocol) = text.split_once('/').unwrap_or((text, "tcp"));
                let port = ports.rsplit(':').next()?.trim();
                (protocol == "tcp").then(|| port.parse().ok())?
            }
            Value::Object(fields) => {
                let is_tcp = fields
                    .get("protocol")
                    .is_none_or(|protocol| protocol.as_str() == Some("tcp"));
                let target = fields.get("target")?;
                let port = target
                    .as_u64()
                    .or_else(|| target.as_str()?.parse().ok())
                    .and_then(|port| u16::try_from(port).ok());
                port.filter(|_| is_tcp)
            }
            _ => None,
        }
    }

    /// Whether the owner's `service` tells its program this port by itself.
    /// `PORT` alone does not count: every service has it, read or not.
    pub(crate) fn is_told(port: u16, service: &Value) -> bool {
        let mut service = service.clone();
        if let Some(environment) = service
            .get_mut("environment")
            .and_then(Value::as_object_mut)
        {
            environment.shift_remove("PORT");
        }
        Self::moved(port, port.wrapping_add(1)).apply(&mut service)
    }

    /// Move the port in the environment, the command and the health check of
    /// `service`. Says whether a setting of the program itself was moved.
    pub(crate) fn apply(self, service: &mut Value) -> bool {
        if self.from == self.to {
            return true;
        }
        let mut is_set = false;
        let environment = service
            .get_mut("environment")
            .and_then(Value::as_object_mut);
        for (_, value) in environment.into_iter().flatten() {
            let Some(text) = value.as_str() else {
                continue;
            };
            let moved = self.text(text);
            // An address of the page moves nothing.
            is_set |= moved != *text && !text.contains("://");
            *value = Value::String(moved);
        }
        for key in ["command", "entrypoint"] {
            is_set |= service.get_mut(key).is_some_and(|words| self.words(words));
        }
        if let Some(test) = service.pointer_mut("/healthcheck/test") {
            self.words(test);
        }
        is_set
    }

    fn words(self, words: &mut Value) -> bool {
        match words {
            Value::String(line) => {
                let moved: Vec<String> = line.split(' ').map(|word| self.text(word)).collect();
                let moved = moved.join(" ");
                let is_new = moved != *line;
                *line = moved;
                is_new
            }
            Value::Array(items) => {
                let mut is_new = false;
                for item in items {
                    is_new |= self.words(item);
                }
                is_new
            }
            _ => false,
        }
    }

    /// The port when it is all of `text`, or follows a colon or an equals
    /// sign in it. Any other number that looks like it is not the port.
    fn text(self, text: &str) -> String {
        let (from, to) = (self.from.to_string(), self.to.to_string());
        if text == from {
            return to;
        }
        let mut out = String::new();
        let mut rest = text;
        while let Some(at) = [":", "="]
            .iter()
            .filter_map(|mark| rest.find(&format!("{mark}{from}")))
            .min()
        {
            let end = at + 1 + from.len();
            out.push_str(&rest[..=at]);
            let goes_on = rest[end..].starts_with(|next: char| next.is_ascii_digit());
            out.push_str(if goes_on { &from } else { &to });
            rest = &rest[end..];
        }
        out.push_str(rest);
        out
    }
}
