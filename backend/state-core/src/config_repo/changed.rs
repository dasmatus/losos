//! What a pushed configuration commit changes, and whether the box may take it.
//!
//! Config sync gates only `modules/overrides.nix`, so a pushed commit may
//! change nothing else: a new `flake.nix` or module would be built as root
//! with no gate at all.

use super::BoxFile;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// The one file a pushed commit may change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Taken {
    /// The settings.
    Overrides,
}

impl Taken {
    /// Its path in the repository.
    #[must_use]
    pub fn path(self) -> &'static str {
        match self {
            Self::Overrides => BoxFile::Overrides.path(),
        }
    }

    /// A regular, non-executable file: never a link, a submodule or a deletion.
    #[must_use]
    pub fn mode(self) -> &'static str {
        match self {
            Self::Overrides => "100644",
        }
    }
}

/// One path that differs between two commits, with its mode in the newer one
/// (`000000` when the newer commit deletes it).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(new)]
pub struct ChangedPath {
    /// The path in the repository.
    path: String,
    /// Git's six digits.
    mode: String,
}

/// Every path that differs between the box's commit and a pushed one.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct Changes(Vec<ChangedPath>);

impl Changes {
    /// Read `git diff --raw --no-renames -z` output: a `:old new sha sha X`
    /// header and a path, each ended by a NUL.
    ///
    /// # Errors
    /// When a header or a path is not where Git puts it.
    pub fn from_raw_z(raw: &str) -> anyhow::Result<Self> {
        let mut fields = raw.split('\0').filter(|field| !field.is_empty());
        let mut out = Vec::new();
        while let Some(header) = fields.next() {
            let mode = header
                .strip_prefix(':')
                .and_then(|rest| rest.split(' ').nth(1))
                .ok_or_else(|| anyhow::anyhow!("unexpected git diff line {header:?}"))?;
            let path = fields
                .next()
                .ok_or_else(|| anyhow::anyhow!("git diff line {header:?} has no path"))?;
            out.push(ChangedPath {
                path: path.to_string(),
                mode: mode.to_string(),
            });
        }
        Ok(Self(out))
    }

    /// Why the box may not take this commit, or `None` when it changes
    /// nothing but [`Taken::Overrides`], as a regular file.
    #[must_use]
    pub fn refusal(&self) -> Option<String> {
        let taken = Taken::Overrides;
        let others: Vec<&str> = self
            .0
            .iter()
            .filter(|change| change.path != taken.path())
            .map(|change| change.path.as_str())
            .collect();
        if let Some(first) = others.first() {
            let more = match others.len() {
                1 => String::new(),
                count => format!(" and {} more", count - 1),
            };
            return Some(format!(
                "it changes {first}{more}, and only {} may change from LosOS Repos",
                taken.path()
            ));
        }
        self.0
            .iter()
            .find(|change| change.mode != taken.mode())
            .map(|change| {
                format!(
                    "it makes {} something other than a regular file",
                    change.path
                )
            })
    }
}
