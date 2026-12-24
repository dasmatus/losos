//! QEMU's monitor (QMP): is the guest running, and please switch it off.

use std::path::Path;
use std::time::Duration;

use anyhow::{bail, ensure, Context as _};
use serde_json::{json, Value};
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
        let status = qmp.run("query-status").await?;
        ensure!(status["running"] == true, "the machine is not running");
        Ok(())
    }

    /// Press the guest's power button.
    ///
    /// # Errors
    /// QEMU does not answer.
    pub(crate) async fn power_button(socket: &Path) -> anyhow::Result<()> {
        let mut qmp = Self::open(socket).await?;
        qmp.run("system_powerdown").await.map(drop)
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
        qmp.answer("QMP").await?;
        qmp.run("qmp_capabilities").await?;
        Ok(qmp)
    }

    async fn run(&mut self, command: &str) -> anyhow::Result<Value> {
        let line = format!("{}\n", json!({ "execute": command }));
        self.ask.write_all(line.as_bytes()).await?;
        self.answer("return").await
    }

    /// The next message with `key`; events in between are skipped.
    async fn answer(&mut self, key: &str) -> anyhow::Result<Value> {
        let wait = async {
            while let Some(line) = self.said.next_line().await? {
                let mut message: Value = serde_json::from_str(&line)?;
                if let Some(why) = message.get("error") {
                    bail!("QEMU says {why}");
                }
                if let Some(found) = message.get_mut(key) {
                    return Ok(found.take());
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
mod tests {
    use super::Qmp;
    use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};

    #[tokio::test]
    async fn a_running_guest_is_well_and_an_event_does_not_confuse_it() {
        let socket = std::env::temp_dir().join(format!("losos-qmp-{}", std::process::id()));
        let _ = std::fs::remove_file(&socket);
        let listener = tokio::net::UnixListener::bind(&socket).expect("a socket");
        tokio::spawn(async move {
            let (stream, _) = listener.accept().await.expect("a caller");
            let (read, mut write) = stream.into_split();
            let mut lines = BufReader::new(read).lines();
            write.write_all(b"{\"QMP\":{}}\n").await.expect("hello");
            lines.next_line().await.expect("capabilities");
            let two = b"{\"event\":\"RESUME\"}\n{\"return\":{}}\n";
            write.write_all(two).await.expect("ready");
            let asked = lines.next_line().await.expect("a line").expect("asked");
            assert!(asked.contains("query-status"), "{asked}");
            let state = b"{\"return\":{\"running\":true}}\n";
            write.write_all(state).await.expect("the state");
        });
        Qmp::running(&socket).await.expect("running");
        std::fs::remove_file(&socket).expect("cleaned up");
        Qmp::running(&socket).await.expect_err("no machine");
    }
}
