//! The files a workbook is handed out as.

use alloc::format;
use alloc::string::String;

/// One format of a download.
#[derive(Clone, Copy, Debug)]
pub enum Download {
    /// One sheet as text.
    Csv,
    /// The native file.
    Sheets,
    /// Excel.
    Xlsx,
    /// `OpenDocument`.
    Ods,
}

impl Download {
    /// The response's `Content-Type`.
    #[must_use]
    pub fn content_type(self) -> &'static str {
        match self {
            Self::Csv => "text/csv; charset=utf-8",
            Self::Sheets => "application/x-tar+xz",
            Self::Xlsx => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            Self::Ods => "application/vnd.oasis.opendocument.spreadsheet",
        }
    }

    /// The response's `Content-Disposition`, for a file named after `id`.
    #[must_use]
    pub fn disposition(self, id: &str) -> String {
        let extension = match self {
            Self::Csv => "csv",
            Self::Sheets => "sheets",
            Self::Xlsx => "xlsx",
            Self::Ods => "ods",
        };
        format!("attachment; filename=\"{id}.{extension}\"")
    }
}

#[cfg(test)]
mod tests {
    use super::Download;

    #[test]
    fn a_file_is_named_after_its_id() {
        assert_eq!(
            Download::Csv.disposition("0a"),
            "attachment; filename=\"0a.csv\""
        );
    }
}
