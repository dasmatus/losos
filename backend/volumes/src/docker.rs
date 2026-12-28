//! Making each Docker daemon know the plugin. Docker looks for a volume
//! driver only when one is asked for, and Swarm sends a task with a volume
//! only to boxes whose Docker already named the driver.

use std::path::Path;
use std::time::Duration;

use anyhow::Context as _;
use losos_volumes_core::daemon::Daemon;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::UnixStream;

/// A Docker daemon's socket.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub struct Docker<'a>(&'a Path);

impl Docker<'_> {
    /// If the daemon does not list the driver yet, have it look for all.
    ///
    /// # Errors
    /// The daemon does not answer.
    pub async fn introduce(&self) -> anyhow::Result<()> {
        let info = self.get("/info").await?;
        if Daemon::knows_driver(&info) {
            return Ok(());
        }
        self.get("/volumes").await.map(drop)
    }

    async fn get(&self, path: &str) -> anyhow::Result<serde_json::Value> {
        let work = async {
            let mut stream = UnixStream::connect(self.0).await?;
            stream.write_all(Daemon::request(path).as_bytes()).await?;
            let mut answer = String::new();
            stream.read_to_string(&mut answer).await?;
            Daemon::body(&answer)
        };
        tokio::time::timeout(Duration::from_secs(30), work)
            .await
            .context("Docker does not answer")?
    }
}
