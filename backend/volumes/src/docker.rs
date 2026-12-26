//! Making each Docker daemon know the plugin. Docker looks for a volume
//! driver only when one is asked for, and Swarm sends a task with a volume
//! only to boxes whose Docker already named the driver.

use std::path::Path;
use std::time::Duration;

use anyhow::Context as _;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::UnixStream;

/// A Docker daemon's socket.
pub struct Docker<'a>(pub &'a Path);

impl Docker<'_> {
    /// If the daemon does not list the driver yet, have it look for all.
    ///
    /// # Errors
    /// The daemon does not answer.
    pub async fn introduce(&self) -> anyhow::Result<()> {
        let info = self.get("/info").await?;
        let known = info["Plugins"]["Volume"].as_array();
        if known.is_some_and(|drivers| drivers.iter().any(|name| name == "losos")) {
            return Ok(());
        }
        self.get("/volumes").await.map(drop)
    }

    async fn get(&self, path: &str) -> anyhow::Result<serde_json::Value> {
        let work = async {
            let mut stream = UnixStream::connect(self.0).await?;
            // HTTP 1.0: the answer ends where the connection does.
            let asked = format!("GET {path} HTTP/1.0\r\nHost: docker\r\n\r\n");
            stream.write_all(asked.as_bytes()).await?;
            let mut answer = String::new();
            stream.read_to_string(&mut answer).await?;
            let (_, body) = answer.split_once("\r\n\r\n").context("no body")?;
            anyhow::Ok(serde_json::from_str(body)?)
        };
        tokio::time::timeout(Duration::from_secs(30), work)
            .await
            .context("Docker does not answer")?
    }
}
