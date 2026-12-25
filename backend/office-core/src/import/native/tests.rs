use super::{ImportError, ImportLimits, Native};

#[test]
fn validate_body_refuses_empty_raw_and_lossy_documents() {
    assert!(Native::check_body("# Trip\n").is_ok());
    assert!(matches!(
        Native::check_body(" \n"),
        Err(ImportError::EmptyBody)
    ));
    assert!(matches!(
        Native::check_body("<w-t>Trip</w-t>"),
        Err(ImportError::RawMarkup)
    ));
    assert!(matches!(
        Native::check_body("Imported from Trip.docx. Formatting was not preserved."),
        Err(ImportError::LossyNotice)
    ));
    assert!(matches!(
        Native::check_body(&"x".repeat(ImportLimits::mdx() + 1)),
        Err(ImportError::BodyTooLarge)
    ));
}
