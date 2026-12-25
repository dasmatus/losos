//! Prepare legacy Office documents for import into native LosOS formats.
//!
//! `losos_office_core::import` names the parts, holds the limits and writes
//! the HTML-compatible document; this opens the ZIP and writes the result.
//! The browser converts it with `DOMParser`; no legacy engine is used.

mod error;
mod package;

pub use error::{CreateError, ImportError};
pub use losos_office_core::import::PreparedOffice;

use crate::office::store::{CreateMode, OfficeStore};
use losos_office_core::capabilities::Capabilities;
use losos_office_core::import::{ImportLimits, Native, Selection, Source};
use package::OpenPackage;
use std::collections::BTreeMap;

/// The same limit `losos-mdx` applies to a source before it is parsed.
pub const MAX_MDX: usize = ImportLimits::mdx();

/// Create a packed native document from the body the browser converted and its
/// pictures: a single `.paperx`/`.slidesx` file, no sibling picture files, its
/// name numbered when taken. Returns the new file id and name.
pub(crate) fn create_imported(
    store: &dyn OfficeStore,
    user: &str,
    file_id: &str,
    source_name: &str,
    body: &str,
    media: &BTreeMap<String, String>,
) -> Result<(String, String), CreateError> {
    let ext = crate::office::extension(source_name).unwrap_or_default();
    let native = Native::converted(source_name, &ext, body, media).map_err(ImportError::from)?;
    let packed = crate::office::archive::pack(native.package())?;
    let (id, info) = store.create(user, file_id, native.name(), &packed, CreateMode::Unique)?;
    Ok((id, info.into_name()))
}

/// One consolidated HTML document for `name`, with no side effects.
pub(crate) fn prepare_office_import(
    name: &str,
    bytes: &[u8],
) -> Result<PreparedOffice, ImportError> {
    if bytes.len() > ImportLimits::package() {
        return Err(ImportError::PackageTooLarge);
    }
    let ext = crate::office::extension(name).unwrap_or_default();
    let selection = match Source::of(&ext)? {
        Source::Text => Selection::plain_text(bytes),
        Source::Package(format) => OpenPackage::open(bytes)?.select(format)?,
    };
    let target = Capabilities::native().import_target(&ext);
    Ok(selection.prepare(name, &ext, target)?)
}

#[cfg(test)]
mod tests;
