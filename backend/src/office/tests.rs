use super::*;
use crate::office::store::DirStore;

fn setup() -> (assert_fs::TempDir, DirStore, Capabilities) {
    let dir = assert_fs::TempDir::new().unwrap();
    std::fs::write(dir.path().join("Note.paper"), b"paper").unwrap();
    std::fs::write(dir.path().join("Report.docx"), b"doc").unwrap();
    std::fs::write(dir.path().join("archive.xyz"), b"x").unwrap();
    let store = DirStore::new(dir.path());
    (dir, store, Capabilities::native())
}

fn person() -> Person {
    Person {
        login: "matus".into(),
        display_name: "Matus".into(),
    }
}

#[test]
fn native_format_opens_native() {
    let (_dir, store, caps) = setup();
    let id = DirStore::id_for("Note.paper");
    let r = open(&store, &caps, &person(), &id).unwrap();
    assert!(matches!(r, OpenResponse::Native { writable: true, .. }));
}

#[test]
fn legacy_format_is_importable() {
    let (_dir, store, caps) = setup();
    let id = DirStore::id_for("Report.docx");
    let r = open(&store, &caps, &person(), &id).unwrap();
    assert!(matches!(r, OpenResponse::Import { .. }));
}

#[test]
fn unsupported_format_is_refused() {
    let (_dir, store, caps) = setup();
    let id = DirStore::id_for("archive.xyz");
    let err = open(&store, &caps, &person(), &id).unwrap_err();
    assert!(matches!(err, OpenError::Unsupported(ext) if ext == "xyz"));
}

#[test]
fn extensions_are_lower_case_and_need_a_stem() {
    assert_eq!(extension("A.DOCX").as_deref(), Some("docx"));
    assert_eq!(extension(".bashrc"), None);
    assert_eq!(extension("README"), None);
}
