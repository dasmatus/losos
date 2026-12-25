//! The folder an app came in, read from the disk.

use super::{AppFolder, Tree};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// The folder of files an app ships, which only root writes.
#[derive(Debug, Clone, Copy)]
pub struct SourceFolder<'a>(pub &'a Path);

impl AppFolder for SourceFolder<'_> {
    type Error = std::io::Error;

    fn read(&self, path: &str) -> std::io::Result<Vec<u8>> {
        std::fs::read(self.0.join(path))
    }

    fn walk(&self) -> std::io::Result<Vec<String>> {
        Tree::walk(self.0)
    }

    fn runs(&self, path: &str) -> std::io::Result<bool> {
        let meta = std::fs::metadata(self.0.join(path))?;
        Ok(meta.permissions().mode() & 0o100 != 0)
    }
}

#[cfg(test)]
mod tests {
    use super::super::Shipped;
    use super::*;

    #[test]
    fn a_folder_on_disk_is_read_named_and_versioned() {
        let source = tempfile::tempdir().unwrap();
        std::fs::create_dir(source.path().join("site")).unwrap();
        for (name, text) in [("site/b", "two"), ("site/a", "one"), ("notes", "x")] {
            std::fs::write(source.path().join(name), text).unwrap();
        }
        let folder = SourceFolder(source.path());
        let shipped = Shipped::new(Some(&folder));
        let mounted = ["site".to_string()].into();
        assert_eq!(shipped.under(&mounted).unwrap(), ["site/a", "site/b"]);
        assert_eq!(shipped.read("site/b").unwrap(), b"two");
        let gone = shipped.read("nope").unwrap_err().0;
        assert_eq!(
            gone,
            "The app's file nope could not be read (No such file or directory (os error 2))."
        );

        let before = shipped.version(&mounted).unwrap();
        // Of "<sha256> false site/a\0<sha256> false site/b\0".
        assert_eq!(before.as_deref(), Some("bc412f5cd9004c76"));
        let program = std::fs::Permissions::from_mode(0o755);
        std::fs::set_permissions(source.path().join("site/a"), program).unwrap();
        assert!(folder.runs("site/a").unwrap());
        assert_ne!(shipped.version(&mounted).unwrap(), before);
    }
}
