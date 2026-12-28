//! QEMU's monitor (QMP): is the guest running, and please switch it off.

use std::path::Path;
use std::time::Duration;

use anyhow::{bail, Context as _};
use losos_machine_core::{Ask, Awaited};
use serde_json::Value;
use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::UnixStream;

/// One conversation with QEMU.
pub(crate) struct Qmp {
    said: Lines<BufReader<OwnedReadHalf>>,
    ask: OwnedWriteHalf,
}

impl Qmp {
    /// Whether the guest at `socket` runs.
    ///
    /// # Errors
    /// QEMU does not answer yet, or the guest is not running.
    pub(crate) async fn running(socket: &Path) -> anyhow::Result<()> {
        let mut qmp = Self::open(socket).await?;
        Awaited::running(&qmp.run(Ask::Status).await?)
    }

    /// Press the guest's power button.
    ///
    /// # Errors
    /// QEMU does not answer.
    pub(crate) async fn power_button(socket: &Path) -> anyhow::Result<()> {
        let mut qmp = Self::open(socket).await?;
        qmp.run(Ask::PowerButton).await.map(drop)
    }

    async fn open(socket: &Path) -> anyhow::Result<Self> {
        let stream = UnixStream::connect(socket)
            .await
            .context("the machine has not started")?;
        let (read, ask) = stream.into_split();
        let mut qmp = Self {
            said: BufReader::new(read).lines(),
            ask,
        };
        qmp.answer(Awaited::Greeting).await?;
        qmp.run(Ask::Capabilities).await?;
        Ok(qmp)
    }

    async fn run(&mut self, ask: Ask) -> anyhow::Result<Value> {
        self.ask.write_all(ask.line().as_bytes()).await?;
        self.answer(Awaited::Answer).await
    }

    /// The next message that is `awaited`; events in between are skipped.
    async fn answer(&mut self, awaited: Awaited) -> anyhow::Result<Value> {
        let wait = async {
            while let Some(line) = self.said.next_line().await? {
                if let Some(found) = awaited.read(&line)? {
                    return Ok(found);
                }
            }
            bail!("QEMU hung up")
        };
        tokio::time::timeout(Duration::from_secs(5), wait)
            .await
            .context("QEMU does not answer")?
    }
}

#[cfg(test)]
mod tests;
