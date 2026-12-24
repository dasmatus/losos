//! GitHub, reached through the plugin host.

use super::cancel_key;
use alloc::string::String;
use alloc::{borrow::ToOwned, format};
use losos_plugin::{http, Cache, Clock};
use losos_report::{Call, FormFields, Transport};
use serde_json::Value;

/// GitHub through the host's `http` import; waits a second at a time so a
/// cancel is seen soon.
pub(super) struct HostTransport {
    id: String,
}

impl HostTransport {
    pub(super) fn new(id: &str) -> Self {
        Self { id: id.to_owned() }
    }
}

impl Transport for HostTransport {
    fn call(&mut self, call: &Call) -> Result<(u16, Value), String> {
        let request = match call {
            Call::Form { url, fields } => http::Request::post(url)
                .header("accept", "application/json")
                .header("content-type", "application/x-www-form-urlencoded")
                .body(fields.form_encoded().into_bytes()),
            Call::Get { url, query, token } => {
                http::Request::get(&format!("{url}?{}", query.form_encoded()))
                    .header("accept", "application/vnd.github+json")
                    .header("authorization", &format!("Bearer {token}"))
            }
            Call::Post { url, body, token } => http::Request::post(url)
                .header("accept", "application/vnd.github+json")
                .header("authorization", &format!("Bearer {token}"))
                .json(body),
        };
        let answer = request
            .header("x-github-api-version", "2022-11-28")
            .header("user-agent", "losos-problems")
            .timeout_ms(30_000)
            .fetch(4 << 20)
            .map_err(|e| format!("GitHub could not be reached: {e}"))?;
        Ok((answer.status, answer.json().unwrap_or(Value::Null)))
    }

    fn wait(&mut self, secs: u64) -> bool {
        for _ in 0..secs {
            if Cache::get(&cancel_key(&self.id)).is_some() {
                return false;
            }
            Clock::sleep_ms(1000);
        }
        Cache::get(&cancel_key(&self.id)).is_none()
    }
}
