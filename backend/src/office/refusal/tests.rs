use super::*;
use crate::cloud::office::import_error;
use crate::office::capabilities::{Capabilities, OfficeMode};
use crate::office::import::prepare_office_import;

struct Offered;

impl Offered {
    /// Whether the importer turns the format away by its name alone.
    fn refused(extension: &str) -> bool {
        matches!(
            prepare_office_import(&format!("a.{extension}"), b"x"),
            Err(ImportError::Unsupported(_))
        )
    }
}

#[test]
fn an_unsupported_format_is_a_422_that_names_it() {
    let refusal = ImportError::Unsupported("rtf".into());
    assert_eq!(import_error(&refusal).status(), 422);
    assert_eq!(refusal.answer()["extension"], "rtf");
    let broken = ImportError::BadPackage("no end".into());
    assert_eq!(import_error(&broken).status(), 400);
    assert!(broken.answer().get("extension").is_none());
}

#[test]
fn every_format_offered_for_import_is_one_the_importer_reads() {
    let types = Capabilities::native();
    for extension in ["doc", "rtf", "ppt", "xls"] {
        assert!(Offered::refused(extension), "{extension}");
        assert!(types.action(extension).is_none(), "{extension}");
    }
    for kind in types
        .extensions()
        .filter(|kind| kind.mode == OfficeMode::Import)
    {
        assert!(!Offered::refused(&kind.extension), "{}", kind.extension);
    }
}
