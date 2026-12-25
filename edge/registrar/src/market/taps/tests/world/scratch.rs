//! A folder that goes with its test.

/// A directory removed when the test ends.
pub(super) struct Scratch(std::path::PathBuf);

impl Scratch {
    pub(crate) fn new() -> Self {
        let n = crate::identity::random_hex(6).unwrap();
        let p = std::env::temp_dir().join(format!("market-taps-{n}"));
        std::fs::create_dir_all(&p).unwrap();
        Self(p)
    }
    pub(crate) fn path(&self) -> &std::path::Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
