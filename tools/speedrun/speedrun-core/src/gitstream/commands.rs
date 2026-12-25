//! One top-level command at a time: blob, commit, reset.

use super::{Cursor, ExportItem, GitChange, PathQuoting, StreamFields};
use crate::error::{Error, Result};
use alloc::{
    string::{String, ToString},
    vec::Vec,
};

impl Cursor<'_> {
    /// One top-level item, or `None` at a clean end of input. Blank
    /// lines and progress/feature noise are consumed and skipped.
    pub(crate) fn parse_one(&mut self) -> Result<Option<ExportItem>> {
        loop {
            let Some(line) = self.next_line() else {
                if self.incomplete() {
                    return Err(Error::Incomplete);
                }
                return Ok(None);
            };
            // Borrowed: Cow is the input slice itself when the line is
            // valid UTF-8, which header lines (almost) always are.
            let text = String::from_utf8_lossy(line);
            let head = text.trim_end();
            if head.is_empty() {
                continue;
            }
            if head == "blob" {
                return Ok(Some(self.parse_blob()?));
            } else if let Some(reference) = head.strip_prefix("commit ") {
                return Ok(Some(self.parse_commit(reference.trim().to_string())?));
            } else if let Some(reference) = head.strip_prefix("reset ") {
                return Ok(Some(self.parse_reset(reference.trim().to_string())?));
            } else if head.starts_with("progress ")
                || head.starts_with("checkpoint")
                || head.starts_with("feature ")
                || head.starts_with("option ")
            {
                continue;
            } else if head.starts_with("tag ") {
                return Err(Error::Corrupt(
                    "fast-export tags are not imported (export them with git)",
                ));
            }
            return Err(Error::Corrupt("unsupported fast-export command"));
        }
    }

    pub(crate) fn parse_blob(&mut self) -> Result<ExportItem> {
        let mut mark = None;
        loop {
            let line = self.need_line("truncated blob")?;
            let text = String::from_utf8_lossy(line);
            let head = text.trim_end();
            if let Some(m) = head.strip_prefix("mark ") {
                mark = Some(m.trim().parse_mark()?);
            } else if head.starts_with("original-oid ") {
                // Git's own id of the blob; the stream's marks are enough.
            } else if let Some(data) = head.parse_data_line(self)? {
                return Ok(ExportItem::Blob {
                    mark: mark.ok_or(Error::Corrupt("blob without mark"))?,
                    data,
                });
            } else {
                return Err(Error::Corrupt("expected data in blob"));
            }
        }
    }

    pub(crate) fn parse_commit(&mut self, reference: String) -> Result<ExportItem> {
        let (mut mark, mut author, mut from) = (None, None, None);
        let mut merges = Vec::new();
        let message;
        loop {
            let line = self.need_line("truncated commit")?;
            let text = String::from_utf8_lossy(line);
            let head = text.trim_end();
            if let Some(rest) = head.strip_prefix("data ") {
                let _ = rest;
                message = self.read_data(head)?;
                break;
            } else if let Some(m) = head.strip_prefix("mark ") {
                mark = Some(m.trim().parse_mark()?);
            } else if let Some(a) = head.strip_prefix("author ") {
                author = Some(a.trim().parse_ident()?);
            } else if head.starts_with("committer ")
                || head.starts_with("encoding ")
                || head.starts_with("original-oid ")
            {
                // Headers speedrun keeps no copy of.
            } else {
                return Err(Error::Corrupt("unexpected commit header line"));
            }
        }

        let mut changes = Vec::new();
        let mut delete_all = false;
        loop {
            // One scan per line: consume it, and rewind only when the
            // line turns out not to belong to this commit (blank or the
            // next top-level command), exactly as the old peek left it.
            let saved = self.pos();
            let Some(line) = self.next_line() else {
                if self.incomplete() {
                    return Err(Error::Incomplete);
                }
                break;
            };
            let text = String::from_utf8_lossy(line);
            let head = text.trim_end();
            if head.is_empty() {
                self.set_pos(saved);
                break;
            } else if head == "deleteall" {
                delete_all = true;
            } else if let Some(m) = head.strip_prefix("from ") {
                from = Some(m.trim().parse_mark()?);
            } else if let Some(m) = head.strip_prefix("merge ") {
                merges.push(m.trim().parse_mark()?);
            } else if let Some(rest) = head.strip_prefix("M ") {
                changes.push(rest.parse_modify(self)?);
            } else if let Some(rest) = head.strip_prefix("D ") {
                changes.push(GitChange::Delete {
                    path: rest.trim().unquote_path(),
                });
            } else if head.starts_with("R ") || head.starts_with("C ") {
                return Err(Error::Corrupt(
                    "fast-export renames/copies are not imported",
                ));
            } else if head.is_top_level() {
                self.set_pos(saved);
                break;
            } else {
                return Err(Error::Corrupt("unexpected file-change line"));
            }
        }
        Ok(ExportItem::Commit {
            reference,
            mark,
            author,
            message,
            from,
            merges,
            changes,
            delete_all,
        })
    }

    pub(crate) fn parse_reset(&mut self, reference: String) -> Result<ExportItem> {
        let mut from = None;
        while self.pos() < self.buf().len() {
            let saved = self.pos();
            let Some(line) = self.next_line() else {
                if self.incomplete() {
                    return Err(Error::Incomplete);
                }
                break;
            };
            let text = String::from_utf8_lossy(line);
            let head = text.trim_end();
            if let Some(m) = head.strip_prefix("from ") {
                from = Some(m.trim().parse_mark()?);
            } else {
                self.set_pos(saved);
                break;
            }
        }
        Ok(ExportItem::Reset { reference, from })
    }
}

pub(crate) trait CommandLine {
    fn is_top_level(&self) -> bool;
}

impl CommandLine for str {
    fn is_top_level(&self) -> bool {
        self == "blob"
            || self.starts_with("commit ")
            || self.starts_with("reset ")
            || self.starts_with("progress ")
            || self.starts_with("checkpoint")
            || self.starts_with("feature ")
            || self.starts_with("tag ")
    }
}
