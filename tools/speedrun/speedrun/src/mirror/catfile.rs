//! Reading git objects as they are, through one `git cat-file`.

use std::io::{BufRead, BufReader, BufWriter, Read, Write};
use std::process::{Child, ChildStdin, ChildStdout, Stdio};

use crate::error::{Area, Result};

use super::gitdir::GitDir;
use super::sha::GitSha;

/// Git object kinds, with their pack type numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Commit = 1,
    Tree = 2,
    Blob = 3,
    Tag = 4,
}

impl Kind {
    fn parse(text: &str) -> Option<Kind> {
        Some(match text {
            "commit" => Kind::Commit,
            "tree" => Kind::Tree,
            "blob" => Kind::Blob,
            "tag" => Kind::Tag,
            _ => return None,
        })
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Kind::Commit => "commit",
            Kind::Tree => "tree",
            Kind::Blob => "blob",
            Kind::Tag => "tag",
        }
    }
}

/// Whether the process sends object bodies or only their kind.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Batch {
    Contents,
    KindOnly,
}

/// One `git cat-file --batch` kept for the whole run, so each object
/// costs a pipe round trip, not a fork.
pub(super) struct CatFile {
    child: Child,
    input: BufWriter<ChildStdin>,
    output: BufReader<ChildStdout>,
    batch: Batch,
    line: String,
}

impl CatFile {
    pub(super) fn start(git: &GitDir, batch: Batch) -> Result<CatFile> {
        let mut child = git
            .command()
            .arg("cat-file")
            .arg(match batch {
                Batch::Contents => "--batch",
                Batch::KindOnly => "--batch-check",
            })
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| GitDir::missing(&e))?;
        let input = BufWriter::new(child.stdin.take().expect("piped stdin"));
        let output = BufReader::new(child.stdout.take().expect("piped stdout"));
        Ok(CatFile {
            child,
            input,
            output,
            batch,
            line: String::new(),
        })
    }

    /// The object's kind and bytes, `None` when git lacks it.
    pub(super) fn read(&mut self, sha: GitSha) -> Result<Option<(Kind, Vec<u8>)>> {
        writeln!(self.input, "{sha}")?;
        self.input.flush()?;
        self.line.clear();
        if self.output.read_line(&mut self.line)? == 0 {
            return Err(Area::Mirror.fail("git cat-file stopped answering"));
        }
        let line = self.line.trim_end();
        if line.ends_with(" missing") || line.ends_with(" ambiguous") {
            return Ok(None);
        }
        let said = || Area::Mirror.fail(format!("git cat-file said: {line}"));
        let mut parts = line.split(' ').skip(1);
        let kind = parts.next().and_then(Kind::parse).ok_or_else(said)?;
        if self.batch == Batch::KindOnly {
            return Ok(Some((kind, Vec::new())));
        }
        let size: usize = parts.next().and_then(|s| s.parse().ok()).ok_or_else(said)?;
        let mut data = vec![0u8; size];
        self.output.read_exact(&mut data)?;
        let mut newline = [0u8; 1];
        self.output.read_exact(&mut newline)?;
        Ok(Some((kind, data)))
    }

    pub(super) fn has(&mut self, sha: GitSha) -> Result<bool> {
        Ok(self.read(sha)?.is_some())
    }
}

impl Drop for CatFile {
    fn drop(&mut self) {
        let _ = self.input.flush();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
