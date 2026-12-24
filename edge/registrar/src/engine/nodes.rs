//! The calls about the Swarm's nodes: list them, and label one. Only a
//! manager can, so a label here is the edge's word, not the box's.

use std::future::Future;

use reqwest::Method;
use serde_json::{json, Value};

use super::{Engine, EngineError};

/// What every [`Engine`] can do with nodes.
pub trait Nodes: Engine {
    /// Every node of the Swarm, as Docker lists it.
    ///
    /// # Errors
    /// As [`Engine::list`].
    fn nodes(&self) -> impl Future<Output = Result<Vec<Value>, EngineError>> + Send {
        async move { self.list("/nodes", &json!({})).await }
    }

    /// Give `node`, one of [`Nodes::nodes`], the label `key`, or take it
    /// away. The rest of what it is told stays.
    ///
    /// # Errors
    /// As [`Engine::json`]; also when someone changed the node since.
    fn label_node(
        &self,
        node: &Value,
        key: &str,
        value: Option<&str>,
    ) -> impl Future<Output = Result<(), EngineError>> + Send {
        let mut spec = node["Spec"].clone();
        if !spec["Labels"].is_object() {
            spec["Labels"] = json!({});
        }
        if let Some(labels) = spec["Labels"].as_object_mut() {
            match value {
                Some(value) => labels.insert(key.to_string(), json!(value)),
                None => labels.remove(key),
            };
        }
        let id = node["ID"].as_str().unwrap_or_default();
        let version = node["Version"]["Index"].as_u64().unwrap_or_default();
        let path = format!("/nodes/{id}/update?version={version}");
        async move {
            self.json(Method::POST, path, Some(spec)).await?;
            Ok(())
        }
    }
}

impl<Any: Engine> Nodes for Any {}
