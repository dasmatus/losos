//! Whether syncing goes on when the app is out of sight: its window closed
//! on a computer, another app in front on an iPhone. It does unless the
//! person said no, which a file says; `mobile/ios` reads the same file.

use std::path::{Path, PathBuf};

pub(crate) struct Stays(PathBuf);

impl Stays {
    /// The choice kept in `own`, the app's data folder.
    pub(crate) fn within(own: &Path) -> Stays {
        Stays(own.join("ends-with-window"))
    }

    pub(crate) fn on(&self) -> bool {
        !self.0.exists()
    }

    pub(crate) fn turn(&self, on: bool) {
        let folder = self.0.parent().unwrap_or(&self.0);
        let done = if on {
            std::fs::remove_file(&self.0)
        } else {
            std::fs::create_dir_all(folder).and_then(|()| std::fs::write(&self.0, ""))
        };
        if let Err(error) = done {
            eprintln!("losos: {error}");
        }
    }
}

#[cfg(test)]
mod tests;
