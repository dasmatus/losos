//! The text a new pull request's description starts as.

use super::Pulls;
use losos_forge_core::pulls::{Field, Template};

impl Pulls<'_> {
    /// The template in the tree of commit `base`; `None` without one.
    pub(super) fn template(&self, base: &str) -> anyhow::Result<Option<String>> {
        let (git, dir) = (self.state().git(), self.dir());
        for folder in Template::folders() {
            let entries = git.ls_tree(&dir, base, folder)?;
            let file = entries.iter().find(|entry| {
                let name = entry.path().rsplit('/').next().unwrap_or_default();
                entry.kind() == "blob" && Template::is_named(name)
            });
            if let Some(file) = file {
                let (bytes, _) = git.blob(&dir, file.oid(), Field::Description.longest())?;
                return Ok(Template::read(&bytes));
            }
        }
        Ok(None)
    }
}
