//! The native document an import becomes.

use super::media::SentMedia;
use super::{ImportError, ImportLimits};
use crate::capabilities::Capabilities;
use crate::file_name::FileName;
use crate::package::{Kind, Package};
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// A converted document ready to be packed and written.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Native {
    /// The file name to create it under.
    name: String,
    package: Package,
}

impl Native {
    /// The document the browser made out of `source_name`, whose extension is
    /// `ext`. The body is validated and the pictures decoded; their names go
    /// in unchanged and every picture lives inside the package.
    /// # Errors
    /// When the body or a picture is refused.
    pub fn converted(
        source_name: &str,
        ext: &str,
        body: &str,
        media: &BTreeMap<String, String>,
    ) -> Result<Native, ImportError> {
        Self::check_body(body)?;
        let media: Vec<(String, Vec<u8>)> = SentMedia::decode(media)?;
        let kind = Kind::from_target(Capabilities::native().import_target(ext));
        let name = Self::file_name(source_name, kind);
        let package = Package::build()
            .kind(kind)
            .name(FileName::stem(&name).to_string())
            .document(body.to_string())
            .media(media)
            .done();
        Ok(Native { name, package })
    }

    /// The packed name a converted document gets: `<stem>.paperx` or
    /// `<stem>.slidesx`. A taken name is numbered when the file is created.
    fn file_name(source_name: &str, kind: Kind) -> String {
        format!("{}.{}", FileName::stem(source_name), kind.packed_ext())
    }

    /// Check the body before anything is written. The browser has already run
    /// `parseMdx`; the server repeats the limits and refuses the old lossy
    /// output so a bug in the page cannot create a broken document.
    fn check_body(body: &str) -> Result<(), ImportError> {
        if body.len() > ImportLimits::mdx() {
            return Err(ImportError::BodyTooLarge);
        }
        if body.trim().is_empty() {
            return Err(ImportError::EmptyBody);
        }
        if body.contains("Imported from ") && body.contains("Formatting was not preserved.") {
            return Err(ImportError::LossyNotice);
        }
        // A namespace survived normalization: the document was not converted.
        if body.contains("<w-t") || body.contains("<a-t") || body.contains("<text-p") {
            return Err(ImportError::RawMarkup);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
