//! Native LosOS Office capabilities: which file types it opens, and how.
//!
//! The web app edits the native formats itself. Legacy Microsoft/ODF formats
//! are imported into native ones, never edited in place. Office offers no
//! other type.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

/// How LosOS Office handles a file type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OfficeMode {
    /// Open in a native LosOS Office editor.
    Native,
    /// Import into a native LosOS Office file (copy/conversion flow).
    Import,
    /// View only (no edit/import flow implemented here).
    View,
}

/// One supported extension.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, losos_fields::Fields)]
#[fields(get(extension, edit, import_target), copy(mode))]
#[serde(rename_all = "camelCase")]
pub struct OfficeType {
    extension: String,
    mode: OfficeMode,
    /// Whether the web app can edit this type directly (native editor).
    edit: bool,
    /// The native target kind for imports, when known.
    #[serde(skip_serializing_if = "Option::is_none")]
    import_target: Option<&'static str>,
}

#[derive(Debug, Clone, Default)]
pub struct Capabilities {
    types: BTreeMap<String, OfficeType>,
}

impl Capabilities {
    /// Every type Office offers.
    #[must_use]
    pub fn native() -> Self {
        let mut types = BTreeMap::new();
        let mut add =
            |ext: &str, mode: OfficeMode, edit: bool, import_target: Option<&'static str>| {
                types.insert(
                    ext.to_ascii_lowercase(),
                    OfficeType {
                        extension: ext.to_ascii_lowercase(),
                        mode,
                        edit,
                        import_target,
                    },
                );
            };

        // Native LosOS Office formats.
        add("md", OfficeMode::Native, true, None);
        add("markdown", OfficeMode::Native, true, None);
        add("paper", OfficeMode::Native, true, None);
        add("slides", OfficeMode::Native, true, None);
        add("tmplt", OfficeMode::Native, true, None);
        // Packed tar.xz variants of the native formats.
        add("paperx", OfficeMode::Native, true, None);
        add("slidesx", OfficeMode::Native, true, None);
        add("tmpltx", OfficeMode::Native, true, None);

        // Legacy document formats: import to native (target chosen by client/importer).
        for ext in ["docx", "docm", "dotx", "odt", "txt"] {
            add(ext, OfficeMode::Import, false, Some("paper"));
        }
        // Presentations: import to native slides/deck.
        for ext in ["pptx", "pptm", "ppsx", "odp", "odg"] {
            add(ext, OfficeMode::Import, false, Some("slides"));
        }
        // Spreadsheets: importable, but target is limited initially.
        for ext in ["xlsx", "xlsm", "xlsb", "ods", "csv"] {
            add(ext, OfficeMode::Import, false, Some("paper"));
        }
        // View-only / import as content where supported later.
        add("pdf", OfficeMode::View, false, None);

        Self { types }
    }

    /// What Office does with files of this extension, in any case.
    #[must_use]
    pub fn action(&self, ext: &str) -> Option<&OfficeType> {
        self.types.get(&ext.to_ascii_lowercase())
    }

    /// The native kind files of this extension are imported into.
    #[must_use]
    pub fn import_target(&self, ext: &str) -> &'static str {
        self.action(ext)
            .and_then(|kind| kind.import_target)
            .unwrap_or("paper")
    }

    pub fn extensions(&self) -> impl Iterator<Item = &OfficeType> {
        self.types.values()
    }

    #[must_use]
    pub fn list(&self) -> Vec<OfficeType> {
        self.types.values().cloned().collect()
    }
}

#[cfg(test)]
mod tests;
