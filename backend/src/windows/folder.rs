//! The person's files folder, made for someone who never opened LosOS Cloud
//! yet; the cloud picks a new home up as it appears.

use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

/// One person's folder in LosOS Cloud's store.
pub(super) struct Home<'store> {
    cloud: &'store Path,
    login: &'store str,
}

impl<'store> Home<'store> {
    pub(super) fn of(cloud: &'store Path, login: &'store str) -> Self {
        Self { cloud, login }
    }

    fn path(&self) -> PathBuf {
        self.cloud.join(self.login)
    }

    /// Where their files are.
    pub(super) fn files(&self) -> PathBuf {
        self.path().join("files")
    }

    /// Make the folder for the user `uid` and group `gid`, unless it is
    /// there. It is made under a dot name and moved into place once it is
    /// LosOS Cloud's: the cloud watches a new folder the moment it appears
    /// (cloud/watch.rs), and one still root's would be refused.
    pub(super) fn ensure(&self, uid: u32, gid: u32) -> anyhow::Result<()> {
        let files = self.files();
        if files.is_dir() {
            return Ok(());
        }
        let home = self.path();
        let (stage, target, made) = if home.is_dir() {
            let stage = home.join(".files-new");
            (stage.clone(), files, vec![stage])
        } else {
            let stage = self.cloud.join(format!(".new-{}", self.login));
            (
                stage.clone(),
                home,
                vec![stage.clone(), stage.join("files")],
            )
        };
        let _ = std::fs::remove_dir_all(&stage);
        for dir in &made {
            std::fs::DirBuilder::new().mode(0o700).create(dir)?;
            std::os::unix::fs::chown(dir, Some(uid), Some(gid))?;
        }
        std::fs::rename(&stage, target)?;
        Ok(())
    }
}
