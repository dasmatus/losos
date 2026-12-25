//! Asking the edge for a box.

use std::path::Path;

use anyhow::{bail, Context as _};
use losos_t3_core::{Answer, Ask, Limit};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::UnixStream;

use crate::wire::Connection;

/// The edge's door.
pub(crate) struct Door;

impl Door {
    /// A connection to the worker of the box the door picked for `key`.
    ///
    /// # Errors
    /// Nobody is at the door, or no box answers it.
    pub(crate) async fn connect(door: &Path, key: String) -> anyhow::Result<Connection> {
        let mut stream = UnixStream::connect(door)
            .await
            .context("this edge does not run agents on boxes right now")?;
        stream.write_all(Ask::new(key).line().as_bytes()).await?;
        // Byte by byte: what follows the line is the worker's.
        let mut line = Vec::new();
        while line.last() != Some(&b'\n') && line.len() < Limit::Line.bytes() {
            let byte = stream.read_u8().await;
            line.push(byte.context("the edge hung up before it found a box")?);
        }
        match Answer::read(&line)? {
            Answer::Box(_) => {
                let (read, write) = stream.into_split();
                Ok(Connection::new(read, write))
            }
            Answer::Error(words) => bail!(words),
        }
    }
}
