//! The `reference-transaction` hook that takes git's writes into the
//! store, beside the write rather than inside it.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use super::Stores;

impl Stores<'_> {
    /// The hook folder every git the server runs is pointed at
    /// (`core.hooksPath`), or `None` without speedrun.
    pub(crate) fn hooks_dir(&self) -> Option<PathBuf> {
        self.0
            .speedrun
            .as_ref()
            .map(|_| self.0.state_dir.join("hooks"))
    }

    fn quote(path: &Path) -> String {
        format!("'{}'", path.display().to_string().replace('\'', r"'\''"))
    }

    /// Write the hook for the speedrun the box runs now. Only
    /// repositories under `repositories/` are mirrored.
    pub(crate) fn write_hook(&self) -> anyhow::Result<()> {
        let (Some(speedrun), Some(dir)) = (self.0.speedrun.as_ref(), self.hooks_dir()) else {
            return Ok(());
        };
        std::fs::create_dir_all(&dir)?;
        let path_line = match self.0.git.parent().filter(|p| !p.as_os_str().is_empty()) {
            Some(bin) => format!("PATH={}:\"$PATH\"; export PATH\n", Self::quote(bin)),
            None => String::new(),
        };
        let script = format!(
            r#"#!/bin/sh
# Written by losos-repos on start; changes are lost.
[ "$1" = committed ] || exit 0
{path_line}# git runs a bare repository's hooks inside it; a worktree's (a
# merge's) are asked where their repository is.
case "$PWD" in
  *.git) dir=$PWD ;;
  *) dir=$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null) || exit 0 ;;
esac
case "$dir" in {root}/*.git) ;; *) exit 0 ;; esac
RUST_LOG=error {speedrun} mirror import --store "${{dir%.git}}.speedrun" "$dir" </dev/null >/dev/null 2>>{log} &
"#,
            root = Self::quote(&self.0.repositories()),
            speedrun = Self::quote(speedrun),
            log = Self::quote(&self.0.state_dir.join("speedrun-mirror.log")),
        );
        let tmp = dir.join(".reference-transaction.tmp");
        std::fs::write(&tmp, script)?;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755))?;
        std::fs::rename(&tmp, dir.join("reference-transaction"))?;
        Ok(())
    }
}
