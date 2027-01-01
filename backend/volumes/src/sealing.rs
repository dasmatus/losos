//! Encrypting a volume on this box, before its blocks reach a copy: plain
//! dm-crypt between the volume's disk and its filesystem. There is no
//! header, so nothing in a copy says how to open it, and no other box can
//! change that.

use std::path::{Path, PathBuf};
use std::process::Stdio;

use anyhow::{ensure, Context as _};
use aws_lc_rs::digest;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::process::Command;

use crate::block::Size;
use crate::device::Device;
use crate::record::Record;

/// The key of one sealed volume: two AES-256 keys, for XTS.
pub struct Key(digest::Digest);

impl Key {
    /// The key of `volume`, from the box's recovery code in `file`: a box
    /// installed again and given its code opens its volumes.
    ///
    /// # Errors
    /// The box has no code yet.
    pub fn of(volume: &Record, file: &Path) -> anyhow::Result<Self> {
        let code = Self::code(file)?;
        let from = format!("losos-volume-key-v1:{code}:{}", volume.id());
        Ok(Self(digest::digest(&digest::SHA512, from.as_bytes())))
    }

    /// The box's recovery code, which every key is made from.
    ///
    /// # Errors
    /// The box has no code yet.
    pub fn code(file: &Path) -> anyhow::Result<String> {
        let code = std::fs::read_to_string(file).context("the box has no recovery code yet")?;
        ensure!(!code.trim().is_empty(), "the box has no recovery code yet");
        Ok(code.trim().to_owned())
    }

    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        self.0.as_ref()
    }
}

impl Device {
    /// The opened disk of `volume`, as the kernel names it: with its NBD
    /// device, since one a dead mount still holds keeps both.
    fn seal_name(&self, volume: &Record) -> String {
        let node = self.node().file_name().unwrap_or_default();
        format!("losos-volume-{}-{}", volume.id(), node.to_string_lossy())
    }

    /// Open the disk with `key`. What is written from now on goes through it.
    ///
    /// # Errors
    /// `cryptsetup`'s.
    pub async fn unseal(&mut self, volume: &Record, key: &Key) -> anyhow::Result<()> {
        let name = self.seal_name(volume);
        let mut command = Command::new("cryptsetup");
        command.args(["open", "--batch-mode", "--type", "plain"]);
        command.args(["--cipher", "aes-xts-plain64", "--key-size", "512"]);
        command.args(["--sector-size", "4096", "--allow-discards"]);
        command
            .args(["--key-file", "-"])
            .arg(self.node())
            .arg(&name);
        command.stdin(Stdio::piped()).stderr(Stdio::piped());
        let mut opening = command.spawn().context("cryptsetup did not start")?;
        let mut stdin = opening.stdin.take().context("cryptsetup reads no key")?;
        stdin.write_all(key.bytes()).await?;
        drop(stdin);
        let done = opening.wait_with_output().await?;
        let said = String::from_utf8_lossy(&done.stderr);
        ensure!(done.status.success(), "cryptsetup: {}", said.trim());
        self.set_seal(Some(name));
        Ok(())
    }

    /// The first block as a filesystem on the disk sees it.
    ///
    /// # Errors
    /// The disk does not answer.
    pub async fn first_block(&self) -> anyhow::Result<Vec<u8>> {
        let mut disk = tokio::fs::File::open(self.disk()).await?;
        let mut block = vec![0; Size::Block as usize];
        disk.read_exact(&mut block).await?;
        Ok(block)
    }

    /// Close an opened disk: now, or once the last process in a mount that
    /// was taken away has left it.
    pub(crate) async fn close_seal(name: &str) {
        if let Err(error) = Self::run("cryptsetup", &["close", "--deferred", name]).await {
            tracing::warn!("{error:#}");
        }
    }

    /// Close every disk an earlier run of this service opened.
    ///
    /// # Errors
    /// The kernel's list cannot be read.
    pub(crate) async fn close_seals() -> anyhow::Result<()> {
        for entry in std::fs::read_dir("/sys/block")? {
            let name = std::fs::read_to_string(entry?.path().join("dm/name")).unwrap_or_default();
            if name.starts_with("losos-volume-") {
                Self::close_seal(name.trim()).await;
            }
        }
        Ok(())
    }

    /// Where the opened disk `name` is.
    pub(crate) fn opened(name: &str) -> PathBuf {
        Path::new("/dev/mapper").join(name)
    }
}

#[cfg(test)]
mod tests;
