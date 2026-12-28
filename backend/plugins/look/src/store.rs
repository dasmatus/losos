//! The look on disk.

use crate::model::{Look, Mine, Store};
use alloc::string::String;
use alloc::{format, vec::Vec};
use losos_plugin::{fs, Config, Fs};

/// The files, from the manifest's config.
pub struct FileStore {
    look: String,
    background: String,
    looks: String,
}

impl FileStore {
    pub(crate) fn from_config() -> Self {
        FileStore {
            look: Config::get_or("lookFile", "/var/lib/losos/look.json"),
            background: Config::get_or("backgroundFile", "/var/lib/losos/background.img"),
            looks: Config::get_or("looksDir", "/var/lib/losos/looks"),
        }
    }

    /// A person's file, `<name>.json` or `<name>.img`; the name has passed
    /// [`crate::model::is_person_name`].
    fn person_file(&self, name: &str, ext: &str) -> String {
        Fs::join(&self.looks, &format!("{name}.{ext}"))
    }

    /// Whether `looks/` is there yet: a path under a root needs the root to
    /// exist, and nobody has a look of their own on a fresh box.
    fn has_looks(&self) -> bool {
        Fs::exists(&self.looks).unwrap_or(false)
    }

    /// Make `looks/` before the first person's file goes into it.
    fn make_looks(&self) -> anyhow::Result<()> {
        Fs::create_dir(&self.looks, Some(0o700))?;
        Ok(())
    }

    fn picture(&self, name: Option<&str>) -> String {
        match name {
            None => self.background.clone(),
            Some(name) => self.person_file(name, "img"),
        }
    }
}

impl Store for FileStore {
    fn load_look(&mut self) -> Look {
        match Fs::read_optional(&self.look) {
            Ok(Some(bytes)) => serde_json::from_slice(&bytes).unwrap_or_else(|e| {
                losos_plugin::Log::warn(&format!(
                    "unreadable look file {}; using the plain look: {e}",
                    self.look
                ));
                Look::default()
            }),
            Ok(None) => Look::default(),
            Err(e) => {
                losos_plugin::Log::warn(&format!(
                    "look file {} unreadable; using the plain look: {e}",
                    self.look
                ));
                Look::default()
            }
        }
    }

    fn save_look(&mut self, look: &Look) -> anyhow::Result<()> {
        let bytes = serde_json::to_vec(look)?;
        Fs::write(&self.look, &bytes, fs::WriteOptions::secret())?;
        Ok(())
    }

    fn load_person(&mut self, name: &str) -> Option<Mine> {
        if !self.has_looks() {
            return None;
        }
        let path = self.person_file(name, "json");
        match Fs::read_optional(&path) {
            Ok(Some(bytes)) => Some(serde_json::from_slice(&bytes).unwrap_or_else(|e| {
                losos_plugin::Log::warn(&format!(
                    "unreadable look file {path}; using the plain look: {e}"
                ));
                Mine::default()
            })),
            Ok(None) => None,
            Err(e) => {
                losos_plugin::Log::warn(&format!(
                    "look file {path} unreadable; using the plain look: {e}"
                ));
                Some(Mine::default())
            }
        }
    }

    fn save_person(&mut self, name: &str, mine: &Mine) -> anyhow::Result<()> {
        let bytes = serde_json::to_vec(mine)?;
        self.make_looks()?;
        Fs::write(
            &self.person_file(name, "json"),
            &bytes,
            fs::WriteOptions::secret(),
        )?;
        Ok(())
    }

    fn write_picture(&mut self, name: Option<&str>, bytes: &[u8]) -> anyhow::Result<()> {
        if name.is_some() {
            self.make_looks()?;
        }
        Fs::write(&self.picture(name), bytes, fs::WriteOptions::secret())?;
        Ok(())
    }

    fn read_picture(&mut self, name: Option<&str>) -> anyhow::Result<Option<Vec<u8>>> {
        if name.is_some() && !self.has_looks() {
            return Ok(None);
        }
        Ok(Fs::read_optional(&self.picture(name))?)
    }

    fn remove_picture(&mut self, name: Option<&str>) -> anyhow::Result<()> {
        if name.is_some() && !self.has_looks() {
            return Ok(());
        }
        Fs::remove_if_present(&self.picture(name))?;
        Ok(())
    }
}
