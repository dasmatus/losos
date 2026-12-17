//! Archives unpacked beneath a job's folder: an artifact, an action or the
//! commit. Every name is made through [`Beneath`], so a link already there,
//! or planted meanwhile, is refused rather than written through.

use super::Beneath;
use std::io::Read;
use std::os::fd::AsFd;
use std::path::{Component, Path, PathBuf};

impl Beneath {
    /// Unpack a gzipped tarball into the folder `dir`, made beforehand.
    /// Files, folders and links only; nothing outside `dir` is touched.
    /// # Errors
    /// When reading or writing the files fails.
    pub fn unpack(&self, archive: &[u8], dir: &Path, strip_first: bool) -> anyhow::Result<()> {
        // MultiGz: the run's artifacts ride as a second gzip member.
        let mut tar = tar::Archive::new(flate2::read::MultiGzDecoder::new(archive));
        tar.set_ignore_zeros(true);
        for entry in tar.entries()? {
            let mut entry = entry?;
            let path = entry.path()?.into_owned();
            let rel: PathBuf = path.components().skip(usize::from(strip_first)).collect();
            if rel.as_os_str().is_empty() {
                continue;
            }
            if !rel.components().all(|c| matches!(c, Component::Normal(_))) {
                anyhow::bail!(
                    "the archive names a path outside its directory: {}",
                    path.display()
                );
            }
            self.unpack_entry(&mut entry, &dir.join(&rel))?;
        }
        Ok(())
    }

    fn unpack_entry<R: Read>(&self, entry: &mut tar::Entry<R>, to: &Path) -> anyhow::Result<()> {
        let mode = entry.header().mode()? & 0o777;
        match entry.header().entry_type() {
            tar::EntryType::Directory => self.create_dir_all(to)?,
            tar::EntryType::Regular | tar::EntryType::Continuous => {
                if let Some(parent) = to.parent() {
                    self.create_dir_all(parent)?;
                }
                let mut bytes = Vec::new();
                entry.read_to_end(&mut bytes)?;
                self.write(to, &bytes)?;
                self.set_mode(to, mode)?;
            }
            tar::EntryType::Symlink => {
                let target = entry.link_name()?.unwrap_or_default().into_owned();
                let (Some(parent), Some(name)) = (to.parent(), to.file_name()) else {
                    return Ok(());
                };
                self.create_dir_all(parent)?;
                let at = self.folder(parent)?;
                rustix::fs::symlinkat(target.as_path(), at.as_fd(), name)?;
            }
            // Hard links, devices and the rest have no place in a job folder.
            _ => {}
        }
        Ok(())
    }
}
