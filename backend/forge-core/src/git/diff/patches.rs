//! A whole `git diff` cut into one piece per file.

use super::{FileDiff, ModeChange, PatchLimit};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// What git printed about one file.
struct Piece {
    /// From the first `@@`; `None` for a file with no hunks: a rename
    /// without changes, a mode change, a binary file.
    hunks: Option<String>,
    mode_change: Option<ModeChange>,
    same_content: bool,
}

impl Piece {
    fn read(text: &str) -> Piece {
        let at = text.find("\n@@ ");
        let header = at.map_or(text, |at| &text[..at]);
        let hunks = at.map(|at| {
            let mut hunks = text[at + 1..].to_string();
            if !hunks.ends_with('\n') {
                hunks.push('\n');
            }
            hunks
        });
        Piece {
            hunks,
            mode_change: ModeChange::parse(header),
            // git names the two blobs of every file whose content differs.
            same_content: !header.lines().any(|line| line.starts_with("index ")),
        }
    }

    /// A file that became another kind of file (a link, say) is printed
    /// as two: the old one deleted, then the new one added.
    fn followed_by(mut self, next: Piece) -> Piece {
        self.hunks = match (self.hunks, next.hunks) {
            (Some(old), Some(new)) => Some(old + &new),
            (old, new) => old.or(new),
        };
        self
    }
}

pub(super) struct Patches(Vec<Piece>);

impl Patches {
    pub(super) fn split(patch: &str) -> Patches {
        let mut out = Vec::new();
        for (i, part) in patch.split("\ndiff --git ").enumerate() {
            let part = if i == 0 {
                match part.strip_prefix("diff --git ") {
                    Some(rest) => rest,
                    None if part.trim().is_empty() => continue,
                    None => part,
                }
            } else {
                part
            };
            out.push(Piece::read(part));
        }
        Patches(out)
    }

    /// Give each file its patch, within [`PatchLimit`].
    pub(super) fn put(self, files: &mut [FileDiff]) {
        let printed: usize = files.iter().map(Self::printed).sum();
        if self.0.len() != printed {
            // The two lists did not line up; better no patch than the wrong one.
            for file in files {
                file.too_large = !file.binary;
            }
            return;
        }
        let mut total = 0usize;
        let mut pieces = self.0.into_iter();
        for file in files {
            let Some(mut piece) = pieces.next() else {
                return;
            };
            if Self::printed(file) == 2 {
                if let Some(next) = pieces.next() {
                    piece = piece.followed_by(next);
                }
            }
            file.mode_change = piece.mode_change;
            file.same_content = piece.same_content;
            if file.binary {
                continue;
            }
            let Some(patch) = piece.hunks else { continue };
            if patch.len() > PatchLimit::File.bytes()
                || total + patch.len() > PatchLimit::Total.bytes()
            {
                file.too_large = true;
                continue;
            }
            total += patch.len();
            file.patch = Some(patch);
        }
    }

    /// How many pieces git prints for a file.
    fn printed(file: &FileDiff) -> usize {
        if file.status == "changed" {
            2
        } else {
            1
        }
    }
}
