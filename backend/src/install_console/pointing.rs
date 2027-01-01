//! The names a carried layout knows its disks by.

use anyhow::Context;
use std::path::Path;

/// Links from a layout's names to the disks of this PC.
pub(super) struct DriveLinks;

impl DriveLinks {
    /// Make each link anew: an earlier run may have left another disk there.
    pub(super) fn make(links: &[(String, String)]) -> anyhow::Result<()> {
        for (link, disk) in links {
            let link = Path::new(link);
            if let Some(folder) = link.parent() {
                std::fs::create_dir_all(folder)
                    .with_context(|| format!("making {}", folder.display()))?;
            }
            if link.is_symlink() {
                std::fs::remove_file(link)
                    .with_context(|| format!("removing {}", link.display()))?;
            }
            std::os::unix::fs::symlink(disk, link)
                .with_context(|| format!("pointing {} at {disk}", link.display()))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
