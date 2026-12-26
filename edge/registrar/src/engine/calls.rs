//! Every call the registrar makes to the mesh's Docker, written over
//! [`Engine::send`], so a test fakes one method and runs the rest.

use std::future::Future;

use base64::Engine as _;
use reqwest::Method;
use serde_json::{json, Value};

use super::{Ask, EngineError, Reply, Task};

/// A Swarm manager's Engine API.
pub trait Engine: Sync {
    /// Send one request. A refusal is a [`Reply`], not an error.
    ///
    /// # Errors
    /// The engine does not answer, or answers with too much.
    fn send(&self, ask: Ask) -> impl Future<Output = Result<Reply, EngineError>> + Send;

    /// Send a request that must succeed, and read its answer as JSON.
    ///
    /// # Errors
    /// As [`Engine::send`], or the engine refuses.
    fn json(
        &self,
        method: Method,
        path: String,
        body: Option<Value>,
    ) -> impl Future<Output = Result<Value, EngineError>> + Send {
        async move {
            let call = format!("{method} {path}");
            let ask = Ask {
                method,
                path,
                body,
                cap: 8 << 20,
                cut: false,
            };
            let reply = self.send(ask).await?;
            let answer = if reply.body.is_empty() {
                Ok(Value::Null)
            } else {
                serde_json::from_slice::<Value>(&reply.body)
            };
            if !(200..300).contains(&reply.status) {
                let said = answer
                    .ok()
                    .and_then(|said| said["message"].as_str().map(str::to_string))
                    .unwrap_or_else(|| String::from_utf8_lossy(&reply.body).into_owned());
                return Err(EngineError::Refused {
                    call,
                    status: reply.status,
                    said,
                });
            }
            answer.map_err(|why| EngineError::Nonsense(format!("{call}: {why}")))
        }
    }

    /// The entries of the list at `path` that `filters` keeps.
    ///
    /// # Errors
    /// As [`Engine::json`], or the answer is no list.
    fn list(
        &self,
        path: &str,
        filters: &Value,
    ) -> impl Future<Output = Result<Vec<Value>, EngineError>> + Send {
        let query =
            reqwest::Url::parse_with_params("http://docker/", [("filters", filters.to_string())])
                .ok()
                .and_then(|url| url.query().map(str::to_string))
                .unwrap_or_default();
        let path = format!("{path}?{query}");
        async move {
            match self.json(Method::GET, path.clone(), None).await? {
                Value::Array(entries) => Ok(entries),
                _ => Err(EngineError::Nonsense(format!("GET {path}: not a list"))),
            }
        }
    }

    /// The ids of the nodes whose engine carries the label `label=value`.
    ///
    /// # Errors
    /// As [`Engine::list`].
    fn nodes_labelled(
        &self,
        label: &str,
        value: &str,
    ) -> impl Future<Output = Result<Vec<String>, EngineError>> + Send {
        let filters = json!({ "label": [format!("{label}={value}")] });
        async move {
            let nodes = self.list("/nodes", &filters).await?;
            Ok(nodes
                .iter()
                .filter_map(|node| node["ID"].as_str().map(str::to_string))
                .collect())
        }
    }

    /// The tasks `filters` keeps: `{"service": [..]}` or `{"label": [..]}`,
    /// where a label is one of the task's container.
    ///
    /// # Errors
    /// As [`Engine::list`].
    fn tasks(&self, filters: Value) -> impl Future<Output = Result<Vec<Task>, EngineError>> + Send {
        async move {
            let tasks = self.list("/tasks", &filters).await?;
            Ok(tasks.iter().filter_map(Task::read).collect())
        }
    }

    /// Remove the service or secret at `path`; one that is gone is fine.
    ///
    /// # Errors
    /// As [`Engine::json`].
    fn remove(&self, path: String) -> impl Future<Output = Result<(), EngineError>> + Send {
        async move {
            match self.json(Method::DELETE, path, None).await {
                Err(why) if !why.is_gone() => Err(why),
                _ => Ok(()),
            }
        }
    }

    /// Keep `value` as the Swarm secret `name`; its id. One of that name
    /// that is there already is used as it is.
    ///
    /// # Errors
    /// As [`Engine::json`].
    fn keep_sealed(
        &self,
        name: &str,
        labels: &Value,
        value: &[u8],
    ) -> impl Future<Output = Result<String, EngineError>> + Send {
        let data = base64::engine::general_purpose::STANDARD.encode(value);
        let spec = json!({ "Name": name, "Labels": labels, "Data": data });
        let path = format!("/secrets/{name}");
        async move {
            let made = match self
                .json(Method::POST, "/secrets/create".into(), Some(spec))
                .await
            {
                Err(why) if why.is_taken() => self.json(Method::GET, path, None).await?,
                made => made?,
            };
            made["ID"]
                .as_str()
                .map(str::to_string)
                .ok_or_else(|| EngineError::Nonsense("a secret without an id".into()))
        }
    }
}
