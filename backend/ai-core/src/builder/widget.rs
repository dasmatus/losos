//! The widget an answer makes.

use alloc::vec::Vec;

use losos_widget::{is_file_name, validate_files, WidgetFile, ENTRY_FILE, MAX_FILES};

use super::{Answer, Fault};

impl Answer {
    /// The widget an answer makes, one the box would keep.
    ///
    /// # Errors
    /// The fault to show.
    pub fn widget(&self) -> Result<Vec<WidgetFile>, Fault> {
        // A model sometimes adds a `README.md`: a file with a name a widget
        // cannot have is dropped before the rest is held to the rules.
        let mut files: Vec<WidgetFile> = self
            .files()
            .iter()
            .filter(|file| is_file_name(file.name()))
            .cloned()
            .collect();
        if !files
            .iter()
            .any(|file| *file.name() == ENTRY_FILE && !file.content().trim().is_empty())
        {
            return Err(Fault::NoWidget);
        }
        files.truncate(MAX_FILES + 1);
        validate_files(&files).map_err(|_| Fault::Unusable)?;
        files.sort_by(|left, right| {
            (*left.name() != ENTRY_FILE, left.name())
                .cmp(&(*right.name() != ENTRY_FILE, right.name()))
        });
        Ok(files)
    }
}
