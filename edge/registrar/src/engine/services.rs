//! The calls about Swarm services: make one, find them, resize one, read
//! what one wrote.

use std::future::Future;

use reqwest::Method;
use serde_json::{json, Value};

use super::{Ask, Engine, EngineError};

/// What every [`Engine`] can do with services.
pub trait Services: Engine {
    /// Create a service from its `ServiceSpec`; its id. The image is taken
    /// as named: no registry is asked for a digest.
    ///
    /// # Errors
    /// As [`Engine::json`]; [`EngineError::is_taken`] when the name is used.
    fn create_service(
        &self,
        spec: Value,
    ) -> impl Future<Output = Result<String, EngineError>> + Send {
        async move {
            let made = self
                .json(Method::POST, "/services/create".into(), Some(spec))
                .await?;
            made["ID"]
                .as_str()
                .map(str::to_string)
                .ok_or_else(|| EngineError::Nonsense("a service without an id".into()))
        }
    }

    /// The services that carry the label `label` (`key` or `key=value`).
    ///
    /// # Errors
    /// As [`Engine::list`].
    fn services_labelled(
        &self,
        label: &str,
    ) -> impl Future<Output = Result<Vec<Value>, EngineError>> + Send {
        let filters = json!({ "label": [label] });
        async move { self.list("/services", &filters).await }
    }

    /// Set how many replicas the service `name` runs. No update is sent
    /// when it runs that many already.
    ///
    /// # Errors
    /// As [`Engine::json`]; [`EngineError::is_gone`] without such a service.
    fn scale(
        &self,
        name: &str,
        replicas: u64,
    ) -> impl Future<Output = Result<(), EngineError>> + Send {
        let path = format!("/services/{name}");
        async move {
            let service = self.json(Method::GET, path.clone(), None).await?;
            let mut spec = service["Spec"].clone();
            let count = &mut spec["Mode"]["Replicated"]["Replicas"];
            if count.as_u64() == Some(replicas) {
                return Ok(());
            }
            *count = json!(replicas);
            let version = service["Version"]["Index"].as_u64().unwrap_or_default();
            let update = format!("{path}/update?version={version}");
            self.json(Method::POST, update, Some(spec)).await?;
            Ok(())
        }
    }

    /// The last `tail` lines a service wrote, in Docker's own log frames,
    /// cut after `cap` bytes.
    ///
    /// # Errors
    /// As [`Engine::send`], or the engine refuses.
    fn service_logs(
        &self,
        name: &str,
        tail: u32,
        cap: usize,
    ) -> impl Future<Output = Result<Vec<u8>, EngineError>> + Send {
        let path = format!("/services/{name}/logs?stdout=true&stderr=true&tail={tail}");
        async move {
            let ask = Ask {
                method: Method::GET,
                path: path.clone(),
                body: None,
                cap,
                cut: true,
            };
            let reply = self.send(ask).await?;
            if reply.status != 200 {
                return Err(EngineError::Refused {
                    call: format!("GET {path}"),
                    status: reply.status,
                    said: String::from_utf8_lossy(&reply.body).into_owned(),
                });
            }
            Ok(reply.body)
        }
    }
}

impl<Any: Engine> Services for Any {}
