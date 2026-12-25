//! The ports an app's services listen on, and the one with its page.

use super::scalar::Scalar;
use crate::apps::{Refusal, ShapeCtx};
use alloc::{
    collections::BTreeSet,
    string::{String, ToString},
    vec::Vec,
};
use serde_json::Value;

/// Each port a service lists, with the service's name, in the file's order.
#[derive(Default)]
pub(super) struct PagePorts {
    listed: Vec<(u16, String)>,
}

impl PagePorts {
    /// Take one `ports` or `expose` entry of `service`.
    pub(super) fn list(&mut self, service: &str, entry: &Value) {
        if let Some(port) = Self::of_entry(entry) {
            self.listed.push((port, service.to_string()));
        }
    }

    /// The container port of a Compose `ports` entry: `8080`, `"80:8080"`,
    /// `"127.0.0.1:80:8080/tcp"`, `{target: 8080}`. None for UDP and ranges.
    fn of_entry(entry: &Value) -> Option<u16> {
        match entry {
            Value::Object(fields) => {
                if fields
                    .get("protocol")
                    .and_then(Value::as_str)
                    .is_some_and(|protocol| protocol != "tcp")
                {
                    return None;
                }
                fields.get("target").and_then(Scalar::port)
            }
            Value::Number(_) => Scalar::port(entry),
            Value::String(text) => {
                let (spec, protocol) = text.split_once('/').unwrap_or((text, "tcp"));
                if protocol != "tcp" {
                    return None;
                }
                spec.rsplit(':').next()?.trim().parse().ok()
            }
            _ => None,
        }
    }

    /// Every port the app listens on, checked, and the one with its page:
    /// the one it asks for (`wanted`), else a service named for the web.
    pub(super) fn checked(
        &self,
        wanted: Option<u16>,
        ctx: &ShapeCtx,
    ) -> Result<(Vec<u16>, Option<u16>), Refusal> {
        let mut all: Vec<u16> = self.listed.iter().map(|(port, _)| *port).collect();
        all.extend(wanted);
        all.sort_unstable();
        all.dedup();
        all.iter().try_for_each(|port| ctx.check_port(*port))?;
        let named_web = |name: &str| ["http", "web", "ui"].iter().any(|word| name.contains(word));
        let primary = wanted.or_else(|| {
            self.listed
                .iter()
                .find(|(_, name)| named_web(name))
                .or_else(|| self.listed.first())
                .map(|(port, _)| *port)
        });
        Ok((all, primary))
    }

    /// The services that hold a port. When no service lists the page's port,
    /// any of them may be the one, so all of them count.
    pub(super) fn listeners(&self, wanted: Option<u16>, services: &[String]) -> BTreeSet<String> {
        let unowned = wanted.is_some_and(|page| !self.listed.iter().any(|(port, _)| *port == page));
        if unowned {
            return services.iter().cloned().collect();
        }
        self.listed.iter().map(|(_, name)| name.clone()).collect()
    }
}
