//! What a vault lists: its notes, its canvases, the other files a note may
//! embed, and its folders.

use super::scan::{Decode, Scanned};
use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use serde::Serialize;

/// One note of a vault.
#[derive(Debug, Clone, Serialize, losos_fields::Fields)]
#[fields(get(path, size, mtime, scanned), build)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    id: i64,
    /// Relative to the vault's folder, with `.note` or `.md`.
    path: String,
    size: u64,
    mtime: i64,
    etag: String,
    #[serde(flatten)]
    scanned: Arc<Scanned>,
}

/// A file in a vault that is not a note: a picture, a PDF, a recording.
#[derive(Debug, Clone, Serialize, losos_fields::Fields)]
#[fields(get(path, size), build)]
#[serde(rename_all = "camelCase")]
pub struct Attachment {
    id: i64,
    path: String,
    mime: String,
    size: u64,
}

#[derive(Debug, Clone, Serialize, losos_fields::Fields)]
#[fields(
    get(root, name, notes, canvases, files, folders),
    set(root),
    edit(name, notes, files, folders)
)]
#[serde(rename_all = "camelCase")]
pub struct Vault {
    /// The folder, relative to the person's home.
    root: String,
    name: String,
    folder_id: i64,
    notes: Vec<Note>,
    /// JSON Canvas files (`.canvas`, `.canvasx`), with the links their nodes make.
    canvases: Vec<Note>,
    files: Vec<Attachment>,
    /// Folders, for the tree, even the empty ones.
    folders: Vec<String>,
}

/// The files of a vault the box reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteKind {
    /// `.note`, MDX, which new notes are, or `.md` as before.
    Markdown,
    /// `.canvas`, JSON Canvas, or `.canvasx`, one packed with its pictures.
    Canvas,
}

impl NoteKind {
    /// What the file called `name` is, or `None` for any other file.
    #[must_use]
    pub fn of(name: &str) -> Option<Self> {
        let ends_with = |ext: &str| {
            name.len() > ext.len()
                && name
                    .get(name.len() - ext.len()..)
                    .is_some_and(|end| end.eq_ignore_ascii_case(ext))
        };
        if ends_with(".note") || ends_with(".md") {
            Some(NoteKind::Markdown)
        } else if ends_with(".canvas") || ends_with(".canvasx") {
            Some(NoteKind::Canvas)
        } else {
            None
        }
    }

    /// The bytes of the longest file that is read.
    #[must_use]
    pub const fn longest() -> usize {
        2 << 20
    }

    /// Whether a file of `size` bytes is read, or only listed.
    #[must_use]
    pub fn is_read(size: u64) -> bool {
        size <= Self::longest() as u64
    }

    /// What `text` says about itself.
    #[must_use]
    pub fn scan(self, text: &str, decode: Decode) -> Scanned {
        match self {
            NoteKind::Markdown => Scanned::note(text, decode),
            NoteKind::Canvas => Scanned::canvas(text, decode),
        }
    }
}

impl Vault {
    /// The vault at `root`, the folder called `name`, with nothing in it
    /// yet. A person's whole home has no name.
    #[must_use]
    pub fn at(root: &str, name: &str, folder_id: i64) -> Self {
        Vault {
            root: root.to_owned(),
            name: if root.is_empty() { "" } else { name }.to_owned(),
            folder_id,
            notes: Vec::new(),
            canvases: Vec::new(),
            files: Vec::new(),
            folders: Vec::new(),
        }
    }

    /// Whether a path in the vault is under a name starting with a dot
    /// (`.obsidian`, `.trash`), which is no part of it, as in Obsidian.
    #[must_use]
    pub fn hides(path: &str) -> bool {
        path.split('/').any(|part| part.starts_with('.'))
    }

    /// The path in the vault of a file at `path` in the home, or `None` for
    /// the vault itself and what it hides.
    #[must_use]
    pub fn relative(&self, path: &str) -> Option<String> {
        let inside = if self.root.is_empty() {
            path
        } else {
            path.get(self.root.len() + 1..).unwrap_or_default()
        };
        (!inside.is_empty() && !Self::hides(inside)).then(|| inside.to_owned())
    }

    /// Add a note to its list.
    pub fn add(&mut self, kind: NoteKind, note: Note) {
        match kind {
            NoteKind::Markdown => self.notes.push(note),
            NoteKind::Canvas => self.canvases.push(note),
        }
    }

    /// Where in the home a note is.
    #[must_use]
    pub fn path_of(&self, note: &Note) -> String {
        if self.root.is_empty() {
            note.path.clone()
        } else {
            format!("{}/{}", self.root, note.path)
        }
    }
}
