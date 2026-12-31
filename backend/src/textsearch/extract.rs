//! One file's text, for the cloud index.
//!
//! What gets read, by file name:
//!
//! * plain text, markup and source code (a long list of extensions, in
//!   `losos_search_core::kind`), and any file with another name whose first
//!   8 KiB are UTF-8 without a NUL byte;
//! * `OpenDocument` text, spreadsheets, presentations and drawings, and Word,
//!   Excel and `PowerPoint` files in their XML formats: the XML inside the zip,
//!   with the tags taken out;
//! * LosOS's packed documents and diagrams, through `xz`: the text alone, not
//!   their pictures;
//! * PDF, through poppler's `pdftotext`, when the unit has it.
//!
//! Pictures, audio, video, archives and the old binary Office formats are
//! skipped without being opened. Every reader is capped: at most
//! [`ReadLimit::Text`] bytes of text are kept per file, a zip member is read
//! to at most 32 MiB however small it claims to be, and `pdftotext` gets 20 seconds.

use crate::office::archive::Plain;
use losos_search_core::kind::Kind;
use losos_search_core::limits::ReadLimit;
use losos_search_core::markup::Markup;
use losos_search_core::plain::PlainText;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

/// The text of the file at `path`, or `None` when it has none worth keeping.
/// `pdftotext` is the binary PDFs go through; `None` skips PDFs.
#[must_use]
pub fn extract(path: &Path, size: u64, pdftotext: Option<&Path>) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    let text = match Kind::of(name) {
        Kind::Skip => return None,
        Kind::Plain => read_plain(path)?,
        Kind::Markup => Markup::text(&read_plain(path)?),
        Kind::Sniff => sniff(path)?,
        Kind::Packed => PlainText::of(&Plain::peek(path, ReadLimit::Plain as usize)?)?,
        Kind::Pdf => pdf(path, size, pdftotext?)?,
        office => {
            if size > ReadLimit::Document as u64 {
                return None;
            }
            let mut zip = zip::ZipArchive::new(File::open(path).ok()?).ok()?;
            let members = office.members(zip.file_names().filter_map(Result::ok));
            let mut text = String::new();
            for member in members {
                if let Some(xml) = read_member(&mut zip, &member) {
                    text.push_str(&Markup::text(&xml));
                    text.push('\n');
                }
                if text.len() >= ReadLimit::Text as usize {
                    break;
                }
            }
            text
        }
    };
    PlainText::kept(text)
}

fn read_plain(path: &Path) -> Option<String> {
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(ReadLimit::Plain as u64)
        .read_to_end(&mut bytes)
        .ok()?;
    PlainText::of(&bytes)
}

/// Read a file of unknown kind if it starts like UTF-8 text.
fn sniff(path: &Path) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let mut head = vec![0; ReadLimit::Sniff as usize];
    let mut got = 0;
    while got < head.len() {
        match file.read(&mut head[got..]) {
            Ok(0) => break,
            Ok(n) => got += n,
            Err(_) => return None,
        }
    }
    head.truncate(got);
    if !PlainText::starts_like_text(&head) {
        return None;
    }
    let mut rest = Vec::new();
    file.take(ReadLimit::Plain as u64 - got as u64)
        .read_to_end(&mut rest)
        .ok()?;
    head.extend_from_slice(&rest);
    Some(String::from_utf8_lossy(&head).into_owned())
}

fn pdf(path: &Path, size: u64, pdftotext: &Path) -> Option<String> {
    if size > ReadLimit::Document as u64 {
        return None;
    }
    let mut cmd = Command::new(pdftotext);
    cmd.args(["-q", "-enc", "UTF-8", "-nopgbrk", "-l", "500"])
        .arg(path)
        .arg("-");
    let deadline = Instant::now() + Duration::from_secs(ReadLimit::PdfSeconds as u64);
    let (status, out) =
        super::run_capped(&mut cmd, ReadLimit::Text as usize * 2, deadline).ok()??;
    // pdftotext exits 1..3 for a damaged or locked file; keep what it wrote.
    if !status.success() && out.is_empty() {
        return None;
    }
    Some(String::from_utf8_lossy(&out).into_owned())
}

fn read_member(zip: &mut zip::ZipArchive<File>, name: &str) -> Option<String> {
    let member = zip.by_name(name).ok()?;
    let mut bytes = Vec::new();
    member
        .take(ReadLimit::Member as u64)
        .read_to_end(&mut bytes)
        .ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(test)]
mod tests;
