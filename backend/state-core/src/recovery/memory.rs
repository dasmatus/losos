//! The in-memory recovery code store the tests use.

use super::CodeStore;
use alloc::format;
use alloc::string::{String, ToString};

/// An in-memory [`CodeStore`], public so the daemon's own tests can reach it.
/// A clone is an independent store: two of them are two boxes.
#[derive(Debug, Default, Clone, losos_fields::Fields)]
#[fields(get(writes))]
pub struct MemoryStore {
    /// The "file". `None` is a missing file.
    file: Option<String>,
    /// How many times [`CodeStore::write_code`] ran. The mint-once assertion.
    writes: usize,
    /// Counter the fake randomness is derived from, so two mints differ.
    seed: u64,
}

impl MemoryStore {
    /// An empty store — no file, as on a fresh appliance.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// A store whose file already holds `contents`, byte for byte.
    #[must_use]
    pub fn with_file(contents: &str) -> Self {
        Self {
            file: Some(contents.to_string()),
            ..Self::default()
        }
    }
}

impl CodeStore for MemoryStore {
    fn read_code(&mut self) -> anyhow::Result<Option<String>> {
        Ok(self.file.clone())
    }

    fn write_code(&mut self, code: &str) -> anyhow::Result<()> {
        self.file = Some(format!("{code}\n"));
        self.writes += 1;
        Ok(())
    }

    /// Not random and not trying to be — a counter run through splitmix64, so
    /// successive mints differ and every test run produces the same bytes.
    fn fresh_bytes(&mut self) -> anyhow::Result<[u8; 16]> {
        let mut out = [0u8; 16];
        for chunk in out.chunks_mut(8) {
            self.seed = self.seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = self.seed;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^= z >> 31;
            chunk.copy_from_slice(&z.to_le_bytes());
        }
        Ok(out)
    }
}
