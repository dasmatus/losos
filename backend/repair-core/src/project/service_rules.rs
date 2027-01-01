//! What of one service's other keys a file here keeps.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

use serde_json::{json, Map, Value};

use super::reachable::Reachable;
use super::{PagePort, Unfit};

/// One service of the project, and the owner's of the same image, which is
/// null for one the owner does not have.
pub(crate) struct ServiceRules<'a> {
    shown: &'a Value,
    own: &'a Value,
    of_the_store: bool,
}

impl<'a> ServiceRules<'a> {
    pub(crate) fn new(shown: &'a Value, own: &'a Value, of_the_store: bool) -> Self {
        Self {
            shown,
            own,
            of_the_store,
        }
    }

    /// Everything but its environment and its volumes. `kept` are the
    /// services of the new file.
    pub(crate) fn shaped(&self, kept: &[String]) -> Result<Map<String, Value>, Unfit> {
        let mut out = Map::new();
        // The owner's version stays: another one may not read its data.
        let image = self.own.get("image").or_else(|| self.shown.get("image"));
        out.insert("image".into(), image.ok_or(Unfit::Shape)?.to_owned());
        for key in [
            "command",
            "entrypoint",
            "working_dir",
            "healthcheck",
            "init",
            "tmpfs",
            "shm_size",
            "stop_signal",
            "stop_grace_period",
        ] {
            if let Some(value) = self.shown.get(key).filter(|value| !value.is_null()) {
                out.insert(key.into(), value.to_owned());
            }
        }
        let user = self.own.get("user").or_else(|| self.shown.get("user"));
        if let Some(user) =
            user.filter(|user| !user.as_str().is_some_and(|name| name.contains('<')))
        {
            out.insert("user".into(), user.to_owned());
        }
        for key in ["command", "healthcheck", "secrets"] {
            let is_kept = self.of_the_store || key == "secrets";
            if let Some(own) = self.own.get(key).filter(|_| is_kept) {
                out.entry(key).or_insert(own.to_owned());
            }
        }
        if let Some(depends) = Reachable::depends(self.shown, kept) {
            out.insert("depends_on".into(), depends);
        }
        if self.own.is_null() {
            // So that the box sees when another service has the port.
            let ports: Vec<u16> = PagePort::listed(self.shown);
            if !ports.is_empty() {
                out.insert("expose".into(), json!(ports));
            }
        }
        Ok(out)
    }
}
