//! The labels of an app's service.

use super::super::scalar::Scalar;
use crate::apps::{Refusal, ShapeCtx};
use alloc::{
    collections::BTreeMap,
    format,
    string::{String, ToString},
};
use serde_json::{json, Value};

/// A service's own labels, and the one the box adds.
pub(super) struct Labels;

impl Labels {
    /// The labels `service` keeps: its own as text, without any under
    /// `traefik.` or `losos.`, which are the box's to set, and whose it is.
    pub(super) fn kept(
        service: &str,
        value: Option<Value>,
        ctx: &ShapeCtx,
    ) -> Result<Value, Refusal> {
        let mut labels = Self::read(service, value)?;
        labels.retain(|key, _| {
            let key = key.trim().to_ascii_lowercase();
            !key.starts_with("traefik.") && !key.starts_with("losos.")
        });
        let whose = if ctx.is_service() {
            "losos.store.id"
        } else {
            "losos.app"
        };
        labels.insert(whose.into(), ctx.release().clone());
        Ok(json!(labels))
    }

    /// Compose takes a map or a list of `key=value`; anything else, or a
    /// value that is not text, is refused.
    fn read(service: &str, value: Option<Value>) -> Result<BTreeMap<String, String>, Refusal> {
        let mut labels = BTreeMap::new();
        let strangely =
            || Refusal::because(format!("The service {service} lists its labels strangely."));
        match value {
            None | Some(Value::Null) => {}
            Some(Value::Object(own)) => {
                for (key, value) in own {
                    let Some(value) = Scalar::text(&value) else {
                        return Refusal::because(format!(
                            "The service {service} sets the label {key} to something that is not text."
                        ));
                    };
                    labels.insert(key, value);
                }
            }
            Some(Value::Array(own)) => {
                for entry in own {
                    let Some(line) = entry.as_str() else {
                        return strangely();
                    };
                    let (key, value) = line.split_once('=').unwrap_or((line, ""));
                    labels.insert(key.to_string(), value.to_string());
                }
            }
            Some(_) => return strangely(),
        }
        Ok(labels)
    }
}
