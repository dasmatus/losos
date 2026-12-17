//! What a pushed configuration commit changes, and whether the box may take it.
//!
//! Config sync gates only `modules/overrides.nix`, so a pushed commit may
//! change nothing else: a new `flake.nix` or module would be built as root
//! with no gate at all.

use serde::{Deserialize, Serialize};

/// The one file a pushed commit may change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Taken {
    Overrides,
}

impl Taken {
    pub(crate) fn path(self) -> &'static str {
        match self {
            Self::Overrides => "modules/overrides.nix",
        }
    }

    /// A regular, non-executable file: never a link, a submodule or a deletion.
    pub(crate) fn mode(self) -> &'static str {
        match self {
            Self::Overrides => "100644",
        }
    }
}

/// One path that differs between two commits, with its mode in the newer one
/// (`000000` when the newer commit deletes it).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangedPath {
    pub path: String,
    pub mode: String,
}

/// Every path that differs between the box's commit and a pushed one.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Changes(pub Vec<ChangedPath>);

impl Changes {
    /// Read `git diff --raw --no-renames -z` output: a `:old new sha sha X`
    /// header and a path, each ended by a NUL.
    pub(crate) fn from_raw_z(raw: &str) -> anyhow::Result<Self> {
        let mut fields = raw.split('\0').filter(|f| !f.is_empty());
        let mut out = Vec::new();
        while let Some(header) = fields.next() {
            let mode = header
                .strip_prefix(':')
                .and_then(|h| h.split(' ').nth(1))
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
    pub(crate) fn refusal(&self) -> Option<String> {
        let taken = Taken::Overrides;
        let others: Vec<&str> = self
            .0
            .iter()
            .filter(|c| c.path != taken.path())
            .map(|c| c.path.as_str())
            .collect();
        if let Some(first) = others.first() {
            let more = match others.len() {
                1 => String::new(),
                n => format!(" and {} more", n - 1),
            };
            return Some(format!(
                "it changes {first}{more}, and only {} may change from LosOS Repos",
                taken.path()
            ));
        }
        self.0
            .iter()
            .find(|c| c.mode != taken.mode())
            .map(|c| format!("it makes {} something other than a regular file", c.path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn changed(path: &str, mode: &str) -> ChangedPath {
        ChangedPath {
            path: path.into(),
            mode: mode.into(),
        }
    }

    #[test]
    fn git_diff_raw_output_is_read_path_by_path() {
        let raw = ":100644 100644 aaaa bbbb M\0modules/overrides.nix\0\
                   :000000 100644 0000 cccc A\0modules/evil file.nix\0";
        assert_eq!(
            Changes::from_raw_z(raw).unwrap(),
            Changes(vec![
                changed("modules/overrides.nix", "100644"),
                changed("modules/evil file.nix", "100644"),
            ])
        );
        assert_eq!(Changes::from_raw_z("").unwrap(), Changes::default());
        assert!(Changes::from_raw_z(":100644 100644 a b M\0").is_err());
    }

    #[test]
    fn only_the_overrides_file_may_change() {
        let ok = Changes(vec![changed("modules/overrides.nix", "100644")]);
        assert_eq!(ok.refusal(), None);
        assert_eq!(Changes::default().refusal(), None);
        let flake = Changes(vec![
            changed("modules/overrides.nix", "100644"),
            changed("flake.nix", "100644"),
            changed("modules/daemon.nix", "100644"),
        ]);
        assert_eq!(
            flake.refusal().as_deref(),
            Some("it changes flake.nix and 1 more, and only modules/overrides.nix may change from LosOS Repos")
        );
    }

    #[test]
    fn the_overrides_file_must_stay_a_regular_file() {
        for mode in ["120000", "100755", "160000", "000000"] {
            let c = Changes(vec![changed("modules/overrides.nix", mode)]);
            assert!(c.refusal().is_some(), "{mode}");
        }
    }
}
