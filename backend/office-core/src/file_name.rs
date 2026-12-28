//! File names: which are valid, their stems and extensions, and the number a
//! taken one gets.

use alloc::format;
use alloc::string::String;

/// The checks on one file name.
pub struct FileName;

impl FileName {
    /// Whether `name` can be a file name: one path component, no control
    /// characters, at most 255 bytes, and not a dot file.
    #[must_use]
    pub fn valid(name: &str) -> bool {
        !name.is_empty()
            && name.len() <= 255
            && !name.starts_with('.')
            && !name.contains('/')
            && !name.contains('\\')
            && !name.chars().any(char::is_control)
            && name.trim() == name
    }

    /// "Report.docx" numbered as "Report (2).docx", "Report (3).docx", …; a
    /// name without a non-empty stem gets "name (2)".
    #[must_use]
    pub fn numbered(name: &str, number: u32) -> String {
        match name.rsplit_once('.') {
            Some((stem, ext)) if !stem.is_empty() => format!("{stem} ({number}).{ext}"),
            _ => format!("{name} ({number})"),
        }
    }

    /// `name` without its last extension, if any.
    #[must_use]
    pub fn stem(name: &str) -> &str {
        name.rsplit_once('.').map_or(name, |(stem, _)| stem)
    }

    /// The extension of the last component of a `/`-separated path, read as
    /// `std::path::Path::extension` reads it: a dot file has none, and empty
    /// and `.` components do not count.
    #[must_use]
    pub fn path_extension(path: &str) -> Option<&str> {
        let file = path
            .split('/')
            .rfind(|part| !part.is_empty() && *part != ".")?;
        if file == ".." {
            return None;
        }
        let (stem, ext) = file.rsplit_once('.')?;
        (!stem.is_empty()).then_some(ext)
    }

    /// Whether `name` is a template, plain or packed.
    #[must_use]
    pub fn is_template(name: &str) -> bool {
        Self::path_extension(name).is_some_and(|ext| {
            ext.eq_ignore_ascii_case("tmplt") || ext.eq_ignore_ascii_case("tmpltx")
        })
    }
}

#[cfg(test)]
mod tests;
