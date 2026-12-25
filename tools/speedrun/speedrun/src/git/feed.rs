//! `git fast-export` as a stream of parsed items: a thread parses its
//! stdout into a channel of 8 items and the importer drops each blob once
//! stored, so memory is the largest blob plus the window (buffering it all
//! peaked at 4.2 GiB).

use crate::prelude::*;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::thread::JoinHandle;

use speedrun_core::gitstream::{ExportItem, StreamParser};

use crate::error::{Fail, Result};

type Item = std::result::Result<ExportItem, String>;

#[derive(losos_fields::Fields)]
#[fields(get(items))]
pub(crate) struct Feed {
    child: Child,
    stderr: JoinHandle<String>,
    producer: JoinHandle<()>,
    items: Receiver<Item>,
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
            .map_err(super::run::GitMissing::git_missing)?;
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
        let producer = std::thread::spawn(move || stdout.produce_chunks(&tx));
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
                .help(stderr.as_bytes().stderr_help()))
        }
    }
}

pub(crate) trait DrainParser {
    /// Send every item the parser holds; `Ok(false)` once the importer
    /// has hung up.
    fn drain_into(&mut self, tx: &SyncSender<Item>) -> std::result::Result<bool, String>;
}

impl DrainParser for StreamParser {
    fn drain_into(&mut self, tx: &SyncSender<Item>) -> std::result::Result<bool, String> {
        loop {
            match self.next_item() {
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
}

pub(crate) trait ProduceChunks {
    fn produce_chunks(self, tx: &SyncSender<Item>);
}

impl ProduceChunks for std::process::ChildStdout {
    fn produce_chunks(self, tx: &SyncSender<Item>) {
        let mut reader = BufReader::with_capacity(64 * 1024, self);
        let mut parser = StreamParser::new();
        let mut pump = || -> std::result::Result<(), String> {
            loop {
                if !parser.drain_into(tx)? {
                    return Ok(());
                }
                let buf = reader.fill_buf().map_err(|e| e.to_string())?;
                if buf.is_empty() {
                    parser.finish();
                    parser.drain_into(tx)?;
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
}
