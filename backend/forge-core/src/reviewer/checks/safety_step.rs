//! A safety step a change takes out.

use crate::reviewer::patch::Line;
use alloc::vec::Vec;

use super::{Kind, Lead, Piece};

/// The check for a dropped `basename`.
pub(super) struct SafetyStep;

impl SafetyStep {
    /// A hunk removes `basename(` (or `file_name()`) and adds a path join
    /// without it: a name that was cut to its last part now goes in whole, so
    /// `../` in it leaves the folder.
    pub(super) fn check(piece: &Piece) -> Vec<Lead> {
        let safe = ["basename(", "file_name()", "path.basename("];
        let removed = piece
            .lines()
            .iter()
            .any(|l| l.kind() == Kind::Removed && safe.iter().any(|s| l.text().contains(s)));
        let kept = piece
            .lines()
            .iter()
            .any(|l| l.kind() == Kind::Added && safe.iter().any(|s| l.text().contains(s)));
        if !removed || kept {
            return Vec::new();
        }
        piece
        .lines()
        .iter()
        .filter(|l| {
            l.kind() == Kind::Added
                && (l.text().contains("path.join(")
                    || l.text().contains(".join(")
                    || l.text().contains("Path::new("))
        })
        .filter_map(Line::number)
        .take(1)
        .map(|number| {
            Lead::new(
                number,
                "path-traversal",
                "The name goes into the path whole now; the old code kept only its last part. A name like `../../etc/passwd` then points outside the folder. Keep only the last part (for example with `basename`) or refuse names with a `/`.",
            )
        })
        .collect()
    }
}
