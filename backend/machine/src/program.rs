//! The programs of the image, run with their words apart and never a shell.

use std::path::Path;
use std::process::Stdio;

use anyhow::{bail, Context as _};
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

    /// The same, with what it writes going into a new file.
    ///
    /// # Errors
    /// The file cannot be made, or the program fails.
    pub(crate) async fn into_file(mut command: Command, file: &Path) -> anyhow::Result<()> {
        let made = std::fs::File::create(file);
        command.stdout(made.with_context(|| format!("making {}", file.display()))?);
        Self::finish(command).await?;
        Ok(())
    }

    async fn finish(mut command: Command) -> anyhow::Result<Vec<u8>> {
        let name = command.as_std().get_program().display().to_string();
        // Not `Command::output`: it would take the stdout back from a file.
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
