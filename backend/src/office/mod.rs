//! LosOS Office: native document opening and format capabilities.
//!
//! Collabora Online / WOPI integration has been removed. Native LosOS
//! Office handles `.md`, `.paper`, `.slides`, and `.tmplt` directly in the web app.
//! Legacy Microsoft/ODF formats are offered for import into native LosOS
//! Office formats (import to native + export), rather than edited in place
//! by an embedded legacy engine.

pub mod actix;
pub mod archive;
pub mod capabilities;
pub mod host;
pub mod import;
pub(crate) mod refusal;
pub mod store;

pub use capabilities::{Capabilities, OfficeMode, OfficeType};
pub use store::{FileInfo, OfficeStore, StoreError};

use serde::{Deserialize, Serialize};

/// What the cloud/folder Office API answers for `open`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum OpenResponse {
    /// The file should be opened in a native LosOS Office editor. The web
    /// app routes by file name/id; this response mainly carries metadata.
    #[serde(rename_all = "camelCase")]
    Native {
        file_id: String,
        name: String,
        writable: bool,
        extension: String,
    },
    /// The file is a legacy format: import it into a native LosOS Office file.
    #[serde(rename_all = "camelCase")]
    Import {
        file_id: String,
        name: String,
        extension: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        import_target: Option<String>,
    },
    /// The file can be viewed but not edited/imported by Office.
    #[serde(rename_all = "camelCase")]
    View {
        file_id: String,
        name: String,
        extension: String,
    },
}

#[derive(Debug, thiserror::Error)]
pub enum OpenError {
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("Office does not open .{0} files")]
    Unsupported(String),
}

#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(display_name), build)]
pub struct Person {
    login: String,
    display_name: String,
}

/// Resolve how `file_id` should be opened for `person`.
pub(crate) fn open(
    store: &dyn OfficeStore,
    capabilities: &Capabilities,
    person: &Person,
    file_id: &str,
) -> Result<OpenResponse, OpenError> {
    let info = store.stat(&person.login, file_id)?;
    let ext = extension(info.name()).unwrap_or_default();
    let action = capabilities
        .action(&ext)
        .ok_or_else(|| OpenError::Unsupported(ext.clone()))?;
    Ok(match action.mode() {
        OfficeMode::Native => OpenResponse::Native {
            file_id: file_id.to_string(),
            name: info.name().clone(),
            writable: info.writable() && action.edit(),
            extension: ext,
        },
        OfficeMode::Import => OpenResponse::Import {
            file_id: file_id.to_string(),
            name: info.into_name(),
            extension: ext,
            import_target: action.import_target().map(str::to_string),
        },
        OfficeMode::View => OpenResponse::View {
            file_id: file_id.to_string(),
            name: info.into_name(),
            extension: ext,
        },
    })
}

/// The extension of a file name, lower case, without the dot.
#[must_use]
pub fn extension(name: &str) -> Option<String> {
    let (stem, ext) = name.rsplit_once('.')?;
    if stem.is_empty() || ext.is_empty() {
        return None;
    }
    Some(ext.to_ascii_lowercase())
}

#[cfg(test)]
mod tests;
