//! `manifest.json`: the format, its version and what the workbook holds.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// The manifest of a `.sheets` file.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Manifest {
    pub format: String,
    pub version: u32,
    pub name: String,
    pub sheets: Vec<String>,
}

impl Manifest {
    /// The manifest of a workbook written now.
    #[must_use]
    pub fn new(name: String, sheets: Vec<String>) -> Self {
        Self {
            format: "losos-sheets".to_string(),
            version: 1,
            name,
            sheets,
        }
    }

    /// The file's bytes.
    /// # Errors
    /// When the JSON cannot be written.
    pub fn to_bytes(&self) -> Result<Vec<u8>, String> {
        serde_json::to_vec_pretty(self).map_err(|e| e.to_string())
    }

    /// Reads a manifest and refuses every format but this one.
    /// # Errors
    /// When it is not a manifest, or one of another format or version.
    pub fn read(bytes: &[u8]) -> Result<Self, String> {
        let manifest: Self =
            serde_json::from_slice(bytes).map_err(|e| format!("bad manifest: {e}"))?;
        if manifest.format != "losos-sheets" || manifest.version != 1 {
            return Err("unsupported .sheets format".to_string());
        }
        Ok(manifest)
    }
}

#[cfg(test)]
mod tests {
    use super::Manifest;
    use alloc::vec::Vec;

    #[test]
    fn only_this_format_is_read() {
        let mut manifest = Manifest::new("Budget".into(), Vec::new());
        let read = Manifest::read(&manifest.to_bytes().unwrap()).unwrap();
        assert_eq!(read.name, "Budget");
        manifest.version = 2;
        let refused = Manifest::read(&manifest.to_bytes().unwrap()).unwrap_err();
        assert_eq!(refused, "unsupported .sheets format");
        assert!(Manifest::read(b"{}")
            .unwrap_err()
            .starts_with("bad manifest"));
    }
}
