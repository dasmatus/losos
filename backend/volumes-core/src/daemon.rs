//! What is asked of a Docker daemon, and what its answers say.

use alloc::format;
use alloc::string::String;

use anyhow::Context as _;
use serde_json::Value;

/// A Docker daemon's side of a plain HTTP exchange.
pub struct Daemon;

impl Daemon {
    /// The request for `path`. HTTP 1.0: the answer ends where the
    /// connection does.
    #[must_use]
    pub fn request(path: &str) -> String {
        format!("GET {path} HTTP/1.0\r\nHost: docker\r\n\r\n")
    }

    /// # Errors
    /// `answer` is no HTTP answer with JSON in it.
    pub fn body(answer: &str) -> anyhow::Result<Value> {
        let (_, body) = answer.split_once("\r\n\r\n").context("no body")?;
        Ok(serde_json::from_str(body)?)
    }

    /// Whether the daemon that told `info` of itself lists this driver.
    #[must_use]
    pub fn knows_driver(info: &Value) -> bool {
        let known = info["Plugins"]["Volume"].as_array();
        known.is_some_and(|drivers| drivers.iter().any(|name| name == "losos"))
    }
}

#[cfg(test)]
mod tests;
