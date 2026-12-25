//! The folders a job sees.

use super::Dirs;
use std::path::Path;

impl Dirs {
    pub(crate) fn new(root: &Path) -> std::io::Result<Dirs> {
        let d = Dirs {
            root: root.to_path_buf(),
            workspace: root.join("workspace"),
            temp: root.join("temp"),
            actions: root.join("actions"),
            home: root.join("home"),
            artifacts: root.join("artifacts"),
        };
        for p in [&d.workspace, &d.temp, &d.actions, &d.home, &d.artifacts] {
            std::fs::create_dir_all(p)?;
        }
        Ok(d)
    }
}
