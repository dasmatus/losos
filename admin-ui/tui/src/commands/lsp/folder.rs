//! The folder of notes, or the wiki, an open file belongs to. It is read
//! only when a link or a tag is being written.

use std::path::{Path, PathBuf};

use losos_cloud_core::notes::scan::Scanned;
use losos_code_help_core::{Page, Vault};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Notes,
    Wiki,
}

/// How much of a folder is read, so one opened by mistake stays quick.
#[repr(u64)]
#[derive(Clone, Copy)]
enum Limit {
    Files = 5_000,
    Depth = 16,
    /// Bytes of one note.
    Note = 1 << 20,
}

#[derive(losos_fields::Fields)]
#[fields(get(kind))]
pub(super) struct Folder {
    #[fields(copy)]
    kind: Kind,
    root: PathBuf,
}

impl Folder {
    /// The nearest folder above a file that Obsidian keeps its settings in,
    /// or that is a clone of a wiki. A `.note` file needs neither.
    pub(super) fn around(path: &Path, note: bool) -> Option<Folder> {
        for folder in path.ancestors().skip(1) {
            let wiki = folder.extension().is_some_and(|ending| ending == "wiki");
            let kind = if wiki { Kind::Wiki } else { Kind::Notes };
            if wiki || folder.join(".obsidian").is_dir() {
                let root = folder.to_path_buf();
                return Some(Folder { kind, root });
            }
        }
        let root = path.parent().filter(|_| note)?.to_path_buf();
        Some(Folder {
            kind: Kind::Notes,
            root,
        })
    }

    /// The folder a file is in, from the top of this one.
    pub(super) fn inside(&self, path: &Path) -> String {
        path.parent().map_or_default(|folder| self.name(folder))
    }

    fn name(&self, path: &Path) -> String {
        let path = path.strip_prefix(&self.root).unwrap_or(path);
        let parts = path.iter().map(|part| part.to_string_lossy());
        parts.collect::<Vec<_>>().join("/")
    }

    /// Every file that is not hidden, sorted.
    fn paths(&self) -> Vec<PathBuf> {
        let mut found = Vec::new();
        let mut folders = vec![(self.root.clone(), 0)];
        while let Some((folder, depth)) = folders.pop() {
            for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
                let hidden = entry.file_name().to_string_lossy().starts_with('.');
                let Some(kind) = entry.file_type().ok().filter(|_| !hidden) else {
                    continue;
                };
                if kind.is_dir() && depth < Limit::Depth as u64 {
                    folders.push((entry.path(), depth + 1));
                } else if kind.is_file() {
                    found.push(entry.path());
                }
                if found.len() as u64 >= Limit::Files as u64 {
                    found.sort_unstable();
                    return found;
                }
            }
        }
        found.sort_unstable();
        found
    }

    fn is_page(path: &Path) -> bool {
        let ending = path.extension().unwrap_or_default();
        ending.eq_ignore_ascii_case("md") || ending.eq_ignore_ascii_case("note")
    }

    fn read(path: &Path) -> Option<String> {
        let long = std::fs::metadata(path).ok()?.len();
        (long <= Limit::Note as u64).then(|| std::fs::read_to_string(path).ok())?
    }

    /// What every note says about itself, beside its path.
    fn notes(&self) -> impl Iterator<Item = (PathBuf, Scanned)> {
        let notes = self
            .paths()
            .into_iter()
            .filter(|path| Folder::is_page(path));
        notes.map(|path| {
            let text = Folder::read(&path).unwrap_or_default();
            let scanned = Scanned::note(&text, |_| None);
            (path, scanned)
        })
    }
}

impl Vault for Folder {
    fn pages(&self) -> Vec<Page> {
        if self.kind == Kind::Notes {
            let pages = self.notes();
            return pages
                .map(|(path, note)| Page::new(self.name(&path), note.aliases().clone()))
                .collect();
        }
        let pages = self
            .paths()
            .into_iter()
            .filter(|path| Folder::is_page(path));
        pages
            .map(|path| Page::new(self.name(&path.with_extension("")), Vec::new()))
            .collect()
    }

    fn files(&self) -> Vec<String> {
        let files = self
            .paths()
            .into_iter()
            .filter(|path| !Folder::is_page(path));
        files.map(|path| self.name(&path)).collect()
    }

    fn tags(&self) -> Vec<String> {
        let notes = self.notes();
        notes.flat_map(|(_, note)| note.tags().clone()).collect()
    }

    fn text(&self, target: &str) -> Option<String> {
        let pages = self.pages();
        Folder::read(&self.root.join(Page::named(&pages, target)?.path()))
    }
}
