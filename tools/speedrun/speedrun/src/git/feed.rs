//! `git fast-export` as a stream of parsed items.
//!
//! A producer thread runs fast-export and parses items off its
//! stdout pipe into a bounded channel (8 items in flight); the
//! importer applies them as they arrive and drops each blob payload
//! after storing it. Peak memory is the largest blob plus the
//! channel window, not the whole stream (buffering everything
//! peaked at 4.2 GiB RSS on this repo's main-only stream).

use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::thread::JoinHandle;

use speedrun_core::gitstream::{ExportItem, StreamParser};

use super::run::{git_missing, stderr_help};
use crate::error::{Fail, Result};

type Item = std::result::Result<ExportItem, String>;

pub(crate) struct Feed {
    child: Child,
    stderr: JoinHandle<String>,
    producer: JoinHandle<()>,
    pub(crate) items: Receiver<Item>,
}

impl Feed {
    /// Start `git fast-export BRANCHES…` in `git_path`.
    pub(crate) fn start(git_path: &Path, branches: &[String]) -> Result<Self> {
        let mut child = Command::new("git")
            .arg("-C")
            .arg(git_path)
            .arg("fast-export")
            .args(branches)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(git_missing)?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| Fail::new("speedrun::import-git", "git fast-export gave no stdout"))?;
        let pipe = child.stderr.take();
        let stderr = std::thread::spawn(move || {
            let mut text = String::new();
            if let Some(pipe) = pipe {
                let _ = pipe.take(65_536).read_to_string(&mut text);
            }
            text
        });
        let (tx, items) = sync_channel::<Item>(8);
        let producer = std::thread::spawn(move || produce(stdout, &tx));
        Ok(Self {
            child,
            stderr,
            producer,
            items,
        })
    }

    /// Wait for git; its stderr explains a failed export.
    pub(crate) fn finish(mut self) -> Result<()> {
        drop(self.items);
        let _ = self.producer.join();
        let status = self.child.wait().map_err(Fail::from)?;
        let stderr = self.stderr.join().unwrap_or_default();
        if status.success() {
            Ok(())
        } else {
            Err(Fail::new("speedrun::import-git", "git fast-export failed")
                .help(stderr_help(stderr.as_bytes())))
        }
    }
}

/// Send every item the parser holds; `Ok(false)` once the importer
/// has hung up.
fn drain(parser: &mut StreamParser, tx: &SyncSender<Item>) -> std::result::Result<bool, String> {
    loop {
        match parser.next_item() {
            Ok(Some(item)) => {
                if tx.send(Ok(item)).is_err() {
                    return Ok(false);
                }
            }
            Ok(None) => return Ok(true),
            Err(e) => return Err(e.to_string()),
        }
    }
}

fn produce(stdout: ChildStdout, tx: &SyncSender<Item>) {
    let mut reader = BufReader::with_capacity(64 * 1024, stdout);
    let mut parser = StreamParser::new();
    let mut pump = || -> std::result::Result<(), String> {
        loop {
            if !drain(&mut parser, tx)? {
                return Ok(());
            }
            let buf = reader.fill_buf().map_err(|e| e.to_string())?;
            if buf.is_empty() {
                parser.finish();
                drain(&mut parser, tx)?;
                return Ok(());
            }
            let n = buf.len();
            parser.push_data(buf);
            reader.consume(n);
        }
    };
    if let Err(e) = pump() {
        let _ = tx.send(Err(e));
    }
}
