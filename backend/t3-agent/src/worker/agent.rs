//! The real agent.

use std::os::unix::process::ExitStatusExt as _;
use std::process::{ExitStatus, Stdio};

use anyhow::Context as _;
use losos_t3_core::{Exit, FilePath, Start, Stream};
use rustix::process::{kill_process, Pid, Signal};
use tokio::process::Command;

use super::leftovers::Leftovers;
use crate::home::Home;
use crate::wire::{Note, Streams};

/// An agent that was started.
pub(crate) struct Agent {
    process: Pid,
}

impl Agent {
    /// Start what `start` asks for, in a process group of its own, with its
    /// streams among `streams`.
    ///
    /// # Errors
    /// The program is not there or does not start.
    pub(crate) fn start(start: &Start, home: &Home, streams: &mut Streams) -> anyhow::Result<Self> {
        let program = start.agent().program();
        let folder = FilePath::new(start.folder()).map(|folder| home.place(&folder));
        let folder = folder.ok().filter(|folder| folder.is_dir());
        let folder = folder.unwrap_or_else(|| home.at().into());
        let mut child = Command::new(program)
            .args(start.arguments())
            .env_remove("LOSOS_T3_HOME")
            .env_remove("LOSOS_T3_HOME_AT")
            .env_remove("LOSOS_T3_LOOPBACK")
            .envs(start.variables())
            .env("HOME", home.at())
            .env("PWD", &folder)
            .current_dir(folder)
            .process_group(0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .with_context(|| format!("{program} does not start on this box"))?;
        let process = child
            .id()
            .and_then(|id| Pid::from_raw(i32::try_from(id).ok()?));
        let process = process.with_context(|| format!("{program} ended at once"))?;
        if let Some(input) = child.stdin.take() {
            streams.sink(Stream::Input, input);
        }
        if let Some(output) = child.stdout.take() {
            streams.source(Stream::Output, output);
        }
        if let Some(errors) = child.stderr.take() {
            streams.source(Stream::Errors, errors);
        }
        let notes = streams.notes();
        tokio::spawn(async move {
            let exit = child.wait().await.map_or(Exit::Code(1), Self::exit);
            let _ = notes.send(Note::Exited(exit));
        });
        Ok(Self { process })
    }

    fn exit(status: ExitStatus) -> Exit {
        match (status.code(), status.signal()) {
            (Some(code), _) => Exit::Code(code),
            (None, Some(signal)) => Exit::Signal(signal),
            (None, None) => Exit::Code(1),
        }
    }

    /// Pass on a signal.
    pub(crate) fn signal(&self, number: i32) {
        if let Some(signal) = Signal::from_named_raw(number) {
            let _ = kill_process(self.process, signal);
        }
    }

    /// What there is to end once it has ended, or has to.
    pub(crate) fn leftovers(&self) -> Leftovers {
        Leftovers::of(self.process)
    }
}
