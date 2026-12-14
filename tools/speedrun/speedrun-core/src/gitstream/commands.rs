//! One top-level command at a time: blob, commit, reset.

use super::*;
use crate::error::{Error, Result};
use alloc::{
    string::{String, ToString},
    vec::Vec,
};

/// One top-level item, or `None` at a clean end of input. Blank
/// lines and progress/feature noise are consumed and skipped.
pub(crate) fn parse_one(cur: &mut Cursor) -> Result<Option<ExportItem>> {
    loop {
        let Some(line) = cur.next_line() else {
            if cur.incomplete {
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
            return Ok(Some(parse_blob(cur)?));
        } else if let Some(reference) = head.strip_prefix("commit ") {
            return Ok(Some(parse_commit(cur, reference.trim().to_string())?));
        } else if let Some(reference) = head.strip_prefix("reset ") {
            return Ok(Some(parse_reset(cur, reference.trim().to_string())?));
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
        } else {
            return Err(Error::Corrupt("unsupported fast-export command"));
        }
    }
}

pub(crate) fn parse_blob(cur: &mut Cursor) -> Result<ExportItem> {
    let mut mark = None;
    loop {
        let line = cur.need_line("truncated blob")?;
        let text = String::from_utf8_lossy(line);
        let head = text.trim_end();
        if let Some(m) = head.strip_prefix("mark ") {
            mark = Some(parse_mark(m.trim())?);
        } else if head.starts_with("original-oid ") {
            continue;
        } else if let Some(data) = parse_data_line(head, cur)? {
            return Ok(ExportItem::Blob {
                mark: mark.ok_or(Error::Corrupt("blob without mark"))?,
                data,
            });
        } else {
            return Err(Error::Corrupt("expected data in blob"));
        }
    }
}

pub(crate) fn parse_commit(cur: &mut Cursor, reference: String) -> Result<ExportItem> {
    let (mut mark, mut author, mut from) = (None, None, None);
    let mut merges = Vec::new();
    let message;
    loop {
        let line = cur.need_line("truncated commit")?;
        let text = String::from_utf8_lossy(line);
        let head = text.trim_end();
        if let Some(rest) = head.strip_prefix("data ") {
            let _ = rest;
            message = read_data(cur, head)?;
            break;
        } else if let Some(m) = head.strip_prefix("mark ") {
            mark = Some(parse_mark(m.trim())?);
        } else if let Some(a) = head.strip_prefix("author ") {
            author = Some(parse_ident(a.trim())?);
        } else if head.starts_with("committer ")
            || head.starts_with("encoding ")
            || head.starts_with("original-oid ")
        {
            continue;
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
        let saved = cur.pos;
        let Some(line) = cur.next_line() else {
            if cur.incomplete {
                return Err(Error::Incomplete);
            }
            break;
        };
        let text = String::from_utf8_lossy(line);
        let head = text.trim_end();
        if head.is_empty() {
            cur.pos = saved;
            break;
        } else if head == "deleteall" {
            delete_all = true;
        } else if let Some(m) = head.strip_prefix("from ") {
            from = Some(parse_mark(m.trim())?);
        } else if let Some(m) = head.strip_prefix("merge ") {
            merges.push(parse_mark(m.trim())?);
        } else if let Some(rest) = head.strip_prefix("M ") {
            changes.push(parse_modify(rest, cur)?);
        } else if let Some(rest) = head.strip_prefix("D ") {
            changes.push(GitChange::Delete {
                path: unquote_path(rest.trim()),
            });
        } else if head.starts_with("R ") || head.starts_with("C ") {
            return Err(Error::Corrupt(
                "fast-export renames/copies are not imported",
            ));
        } else if is_top_level(head) {
            cur.pos = saved;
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

pub(crate) fn parse_reset(cur: &mut Cursor, reference: String) -> Result<ExportItem> {
    let mut from = None;
    while cur.pos < cur.buf.len() {
        let saved = cur.pos;
        let Some(line) = cur.next_line() else {
            if cur.incomplete {
                return Err(Error::Incomplete);
            }
            break;
        };
        let text = String::from_utf8_lossy(line);
        let head = text.trim_end();
        if let Some(m) = head.strip_prefix("from ") {
            from = Some(parse_mark(m.trim())?);
        } else {
            cur.pos = saved;
            break;
        }
    }
    Ok(ExportItem::Reset { reference, from })
}

pub(crate) fn is_top_level(head: &str) -> bool {
    head == "blob"
        || head.starts_with("commit ")
        || head.starts_with("reset ")
        || head.starts_with("progress ")
        || head.starts_with("checkpoint")
        || head.starts_with("feature ")
        || head.starts_with("tag ")
}
