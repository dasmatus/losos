//! The programs of the image, run with their words apart and never a shell.

use std::path::Path;
use std::process::Stdio;

use anyhow::{bail, ensure, Context as _};
use tokio::io::AsyncReadExt as _;
use tokio::process::Command;

/// The user QEMU and everything that reads the guest's image runs as. The
/// daemon's firewall knows it by this number (`modules/docker/fence.nix`).
#[derive(Debug, Clone, Copy)]
#[repr(u32)]
pub(crate) enum User {
    Guest = 8006,
}

/// One program and its words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Program {
    pub name: &'static str,
    pub words: Vec<String>,
}

impl Program {
    pub(crate) fn new(name: &'static str, words: &[&str]) -> Self {
        Self {
            name,
            words: words.iter().map(ToString::to_string).collect(),
        }
    }

    /// Add a path as the next word.
    #[must_use]
    pub(crate) fn path(mut self, path: &Path) -> Self {
        self.words.push(path.display().to_string());
        self
    }

    pub(crate) fn command(&self) -> Command {
        let mut command = Command::new(self.name);
        command.args(&self.words);
        command
    }

    /// The same, as the guest's user.
    pub(crate) fn as_guest(&self) -> Command {
        let mut command = self.command();
        command.uid(User::Guest as u32).gid(User::Guest as u32);
        command
    }

    /// Wait for `command` to end well and give back what it wrote.
    ///
    /// # Errors
    /// It cannot start, or it fails; then with its own last words.
    pub(crate) async fn output(mut command: Command) -> anyhow::Result<Vec<u8>> {
        command.stdout(Stdio::piped());
        Self::finish(command).await
    }

    /// The same, with what it writes going into a new file of at most `room`
    /// bytes. One that writes more is stopped, and its file removed.
    ///
    /// # Errors
    /// The file cannot be made, it is too long, or the program fails.
    pub(crate) async fn into_file(
        mut command: Command,
        file: &Path,
        room: u64,
    ) -> anyhow::Result<()> {
        let mut made = tokio::fs::File::create(file)
            .await
            .with_context(|| format!("making {}", file.display()))?;
        let mut running = command
            .stdout(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .context("starting the unpacking")?;
        let from = running.stdout.take().context("nothing to unpack from")?;
        let wrote = tokio::io::copy(&mut from.take(room.saturating_add(1)), &mut made).await;
        if !matches!(wrote, Ok(bytes) if bytes <= room) {
            drop(running);
            let _ = std::fs::remove_file(file);
            wrote.context("writing the image")?;
            bail!("the image is larger than the machine's disk");
        }
        made.sync_all().await.context("writing the image")?;
        let done = running.wait().await?;
        ensure!(done.success(), "unpacking the image failed ({done})");
        Ok(())
    }

    async fn finish(mut command: Command) -> anyhow::Result<Vec<u8>> {
        let name = command.as_std().get_program().display().to_string();
        command.stderr(Stdio::piped()).kill_on_drop(true);
        let running = command
            .spawn()
            .with_context(|| format!("starting {name}"))?;
        let done = running.wait_with_output().await?;
        if !done.status.success() {
            let said = String::from_utf8_lossy(&done.stderr);
            bail!("{name} failed ({}): {}", done.status, said.trim());
        }
        Ok(done.stdout)
    }

    /// Hand the file at `path` to the guest's user.
    ///
    /// # Errors
    /// The file is not there, or this process may not give it away.
    pub(crate) fn give(path: &Path) -> anyhow::Result<()> {
        let guest = Some(User::Guest as u32);
        std::os::unix::fs::chown(path, guest, guest)
            .with_context(|| format!("giving {} to the machine", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::Program;

    #[tokio::test]
    async fn what_a_program_writes_is_kept_only_while_it_fits() {
        let file = std::env::temp_dir().join(format!("losos-machine-{}", std::process::id()));
        let zeros = |bytes| Program::new("head", &["-c", bytes, "/dev/zero"]).command();
        Program::into_file(zeros("100"), &file, 100)
            .await
            .expect("it fits");
        assert_eq!(std::fs::metadata(&file).expect("kept").len(), 100);

        let long = Program::into_file(zeros("101"), &file, 100).await;
        assert!(long.expect_err("too long").to_string().contains("larger"));
        assert!(!file.exists());

        // One that never ends is stopped.
        let endless = Program::new("cat", &["/dev/zero"]).command();
        assert!(Program::into_file(endless, &file, 100).await.is_err());

        let failing = Program::new("cat", &["/no/such/file"]).command();
        assert!(Program::into_file(failing, &file, 100).await.is_err());
        let _ = std::fs::remove_file(&file);
    }
}
