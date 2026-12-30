//! What is installed, from the two places that keep it.

use crate::{Deploy, Deployed};
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use losos_plugin::{Caller, Config, Dispatch, Fs, Log, Request, Response};
use serde_json::Value;

/// The box's apps and the store's services.
#[derive(Debug, Clone, Copy)]
pub struct Sources;

impl Sources {
    /// The apps first, then the services, each in the order it is kept.
    ///
    /// # Errors
    /// lososd's own refusal, when it does not let `caller` read the apps.
    pub fn read(caller: Caller) -> Result<Vec<Deployed>, Response> {
        let mut found = Self::apps(caller)?;
        found.extend(Self::services());
        Ok(found)
    }

    /// Through lososd's own route, which also knows a job that stopped.
    fn apps(caller: Caller) -> Result<Vec<Deployed>, Response> {
        let asked = Request {
            method: "GET".to_string(),
            path: "/api/apps".to_string(),
            route: String::new(),
            params: Vec::new(),
            query: String::new(),
            headers: Vec::new(),
            body: Vec::new(),
            caller,
        };
        let answer = Dispatch::call(asked).map_err(|error| Response::failed(&error))?;
        if answer.status != 200 {
            return Err(answer);
        }
        let doc: Value = serde_json::from_slice(&answer.body).unwrap_or_default();
        Ok(Self::list(&doc["apps"])
            .iter()
            .filter_map(Deployed::app)
            .collect())
    }

    fn services() -> Vec<Deployed> {
        let dir = Config::get_or("store", "/var/lib/losos/store");
        let kept = Self::file(&format!("{dir}/store.json"));
        Self::list(&kept["installed"])
            .iter()
            .filter_map(|record| {
                Deployed::service(record, |id| {
                    Deploy::parse(&Self::file(&format!("{dir}/deploys/{id}.json")))
                })
            })
            .collect()
    }

    fn list(rows: &Value) -> &[Value] {
        rows.as_array().map_or_default(Vec::as_slice)
    }

    /// A file that is missing or does not parse is null.
    fn file(path: &str) -> Value {
        match Fs::read_optional(path) {
            Ok(Some(bytes)) => serde_json::from_slice(&bytes).unwrap_or_default(),
            Ok(None) => Value::Null,
            Err(error) => {
                Log::warn(&format!("{path} is unreadable: {error}"));
                Value::Null
            }
        }
    }
}
