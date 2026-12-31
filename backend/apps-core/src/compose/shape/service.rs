//! One service of a Compose file shaped for this box: the keys it keeps,
//! drops or rewrites, its mounts and its ports.

use super::super::scalar::Scalar;
use super::{
    environment::Environment, labels::Labels, mount::Mount, service_key::ServiceKey, Shaper,
};
use crate::apps::Refusal;
use alloc::{format, string::String, vec::Vec};
use serde_json::{json, Map, Value};

impl Shaper<'_> {
    /// Shape the service `name`.
    pub(super) fn service(
        &mut self,
        name: &str,
        asked: Value,
    ) -> Result<Map<String, Value>, Refusal> {
        let Value::Object(asked) = asked else {
            return Refusal::because(format!("The service {name} is not a map of settings."));
        };
        let mut shaped = Map::new();
        for (key, value) in asked {
            let kept = match ServiceKey::of(&key, self.ctx.is_service()) {
                ServiceKey::Kept => Some(value),
                ServiceKey::Dropped => None,
                ServiceKey::Read => self.setting(name, &key, value)?,
            };
            if let Some(kept) = kept {
                shaped.insert(key, kept);
            }
        }
        if !shaped.get("image").is_some_and(Value::is_string) {
            return Refusal::because(format!(
                "The service {name} names no image. Apps here are not built on the box."
            ));
        }
        let labels = Labels::kept(name, shaped.remove("labels"), self.ctx)?;
        shaped.insert("labels".into(), labels);
        self.harden(&mut shaped);
        Ok(shaped)
    }

    /// The settings every service gets, whatever it asked for. Images the
    /// Store offers may need a user of their own; an app's gets the account's.
    fn harden(&self, service: &mut Map<String, Value>) {
        if !self.ctx.is_service() {
            let uid = self.ctx.run_as().uid();
            service.insert("user".into(), json!(format!("{uid}:{uid}")));
        }
        service.insert("cap_drop".into(), json!(["ALL"]));
        let hosts: Vec<String> = self
            .service_names
            .iter()
            .map(|name| format!("{name}:127.0.0.1"))
            .collect();
        service.insert("extra_hosts".into(), json!(hosts));
    }

    /// One setting `key` of the service: what is kept of it, if anything.
    fn setting(&mut self, name: &str, key: &str, value: Value) -> Result<Option<Value>, Refusal> {
        match key {
            "network_mode" if value.as_str() == Some("host") => Ok(None),
            "restart" => {
                let ok = value.as_str().is_some_and(|policy| {
                    matches!(policy, "no" | "always" | "on-failure" | "unless-stopped")
                });
                if !ok {
                    return Refusal::because(format!(
                        "The service {name} has a strange restart policy."
                    ));
                }
                Ok(Some(value))
            }
            "ports" | "expose" => {
                let Value::Array(list) = value else {
                    return Refusal::because(format!(
                        "The service {name} lists its {key} strangely."
                    ));
                };
                for entry in &list {
                    self.ports.list(name, entry);
                }
                Ok(None)
            }
            "environment" => Ok(Some(Environment::read(name, value)?)),
            "env_file" => self.env_files(name, value).map(Some),
            "user" => match Scalar::text(&value) {
                Some(user) => Ok(Some(json!(user))),
                None => Refusal::because(format!("The service {name} names a strange user.")),
            },
            "tmpfs" | "labels" => Ok(Some(value)),
            "healthcheck" => Self::health(name, value).map(Some),
            "volumes" => {
                let Value::Array(list) = value else {
                    return Refusal::because(format!(
                        "The service {name} lists its volumes strangely."
                    ));
                };
                let mut mounts = Vec::new();
                for entry in &list {
                    mounts.push(Mount::read(name, entry)?.placed(name, self)?);
                }
                Ok(Some(Value::Array(mounts)))
            }
            "secrets" | "configs" => self.shares(name, key, value).map(Some),
            _ => Refusal::because(format!(
                "The service {name} asks for {key}, which apps on this box cannot have."
            )),
        }
    }

    /// The check that says whether a service works, in the keys a stack has.
    fn health(name: &str, value: Value) -> Result<Value, Refusal> {
        let Value::Object(mut check) = value else {
            return Refusal::because(format!("The service {name} has a strange health check."));
        };
        check.retain(|key, value| {
            !value.is_null()
                && matches!(
                    key.as_str(),
                    "test"
                        | "interval"
                        | "timeout"
                        | "retries"
                        | "start_period"
                        | "start_interval"
                        | "disable"
                )
        });
        Ok(Value::Object(check))
    }
}
