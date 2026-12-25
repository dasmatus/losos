//! A whole `git diff` cut into one piece per file.

use super::{FileDiff, PatchLimit};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// Each file's patch from its first `@@`; `None` for a file with no hunks:
/// a rename without changes, a mode change, a binary file.
pub(super) struct Patches(pub(super) Vec<Option<String>>);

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
            let hunks = part.find("\n@@ ").map(|at| {
                let mut hunks = part[at + 1..].to_string();
                if !hunks.ends_with('\n') {
                    hunks.push('\n');
                }
                hunks
            });
            out.push(hunks);
        }
        Patches(out)
    }

    /// Give each file its patch, within [`PatchLimit`].
    pub(super) fn put(self, files: &mut [FileDiff]) {
        if self.0.len() != files.len() {
            // The two lists did not line up; better no patch than the wrong one.
            for file in files {
                file.too_large = !file.binary;
            }
            return;
        }
        let mut total = 0usize;
        for (file, patch) in files.iter_mut().zip(self.0) {
            if file.binary {
                continue;
            }
            let Some(patch) = patch else { continue };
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
}
