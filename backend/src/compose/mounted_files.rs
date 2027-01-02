//! The files an app ships and its services mount, laid out as root in
//! [`super::StackPlace::root`]: one folder a service, named by what it holds, so
//! a changed file replaces only the services that read it.

use super::{Shipped, SourceFolder, Stack, Tree};
use crate::apps::ShapeCtx;
use std::collections::BTreeSet;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};

/// The mounted files of one app.
pub(super) struct MountedFiles<'a> {
    ctx: &'a ShapeCtx,
}

impl<'a> MountedFiles<'a> {
    pub(super) fn new(ctx: &'a ShapeCtx) -> Self {
        Self { ctx }
    }

    /// The mounted files, each service's in a folder named by what it holds.
    pub(super) fn lay_out(&self, stack: &Stack, source: Option<&Path>) -> std::io::Result<()> {
        let Some(source) = source.filter(|_| !stack.folders().is_empty()) else {
            return Ok(());
        };
        let home = PathBuf::from(self.ctx.place().mounted(self.ctx.run_as()));
        // Search only: a path no one else can list, down to files that are
        // the container's alone.
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o711)
            .create(&home)?;
        stack
            .folders()
            .iter()
            .try_for_each(|(folder, mounted)| self.lay_folder(&home, folder, mounted, source))
    }

    /// One folder of mounted files, owned by the container's user. A Store
    /// service's user can be any, so all may read its files, at a path only
    /// Docker is told. A folder already there is left as it is.
    fn lay_folder(
        &self,
        home: &Path,
        folder: &str,
        mounted: &BTreeSet<String>,
        source: &Path,
    ) -> std::io::Result<()> {
        let place = home.join(folder);
        if place.exists() {
            return Ok(());
        }
        let staged = home.join(".next");
        if staged.exists() {
            std::fs::remove_dir_all(&staged)?;
        }
        std::fs::create_dir(&staged)?;
        for file in Shipped::new(Some(&SourceFolder::new(source))).under(mounted)? {
            let to = staged.join(&file);
            if let Some(parent) = to.parent() {
                std::fs::create_dir_all(parent)?;
            }
            // A file from the Nix store is read-only, its copy too.
            std::fs::copy(source.join(&file), &to)?;
            let runs = std::fs::metadata(&to)?.permissions().mode() & 0o100;
            std::fs::set_permissions(&to, std::fs::Permissions::from_mode(0o600 | runs))?;
        }
        let reader = self.ctx.run_as().container_uid();
        Tree::own_tree(&staged, (!self.ctx.is_service()).then_some(reader))?;
        std::fs::rename(&staged, &place)
    }
}
