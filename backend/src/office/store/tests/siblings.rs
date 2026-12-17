use super::*;

#[test]
fn create_lands_beside_the_file_and_numbers_a_taken_name() {
    let (_dir, s) = store();
    let beside = DirStore::id_for("Work/Plan.docx");
    let (id, info) = s
        .create("u", &beside, "Plan.pdf", b"pdf", CreateMode::Unique)
        .unwrap();
    assert_eq!(id, DirStore::id_for("Work/Plan.pdf"));
    assert_eq!(info.name, "Plan.pdf");
    let (id2, info2) = s
        .create("u", &beside, "Plan.pdf", b"pdf", CreateMode::Unique)
        .unwrap();
    assert_eq!(id2, DirStore::id_for("Work/Plan (2).pdf"));
    assert_eq!(info2.name, "Plan (2).pdf");
    assert_eq!(
        s.create("u", &beside, "Plan.pdf", b"x", CreateMode::Exact),
        Err(StoreError::Exists)
    );
    s.create("u", &beside, "Plan.pdf", b"new", CreateMode::Overwrite)
        .unwrap();
    assert_eq!(s.read("u", &id).unwrap(), b"new");
    assert_eq!(
        s.create("u", &beside, "../x.docx", b"x", CreateMode::Unique),
        Err(StoreError::InvalidName)
    );
}

#[test]
fn read_beside_reads_a_plain_relative_sibling() {
    let (dir, s) = store();
    // `store()` makes Work/Plan.docx.
    std::fs::write(dir.path().join("Work/tent.png"), b"PNG").unwrap();
    std::fs::create_dir(dir.path().join("Work/images")).unwrap();
    std::fs::write(dir.path().join("Work/images/tent.png"), b"nested").unwrap();
    let beside = DirStore::id_for("Work/Plan.docx");
    assert_eq!(s.read_beside("u", &beside, "tent.png").unwrap(), b"PNG");
    assert_eq!(
        s.read_beside("u", &beside, "images/tent.png").unwrap(),
        b"nested"
    );
    // `..`, absolute, backslash and empty are refused.
    for bad in [
        "..",
        "../Plan.docx",
        "images/../tent.png",
        "/etc/passwd",
        "images\\tent.png",
        "",
        ".",
    ] {
        assert!(s.read_beside("u", &beside, bad).is_err(), "{bad:?}");
    }
    // A symlink out of the folder is not a way in.
    std::os::unix::fs::symlink("/etc/passwd", dir.path().join("Work/link.png")).unwrap();
    assert!(s.read_beside("u", &beside, "link.png").is_err());
}

#[test]
fn rename_moves_the_id_with_the_name() {
    let (_dir, s) = store();
    let id = DirStore::id_for("Work/Plan.docx");
    let (new_id, info) = s.rename("u", &id, "Budget.docx").unwrap();
    assert_eq!(new_id, DirStore::id_for("Work/Budget.docx"));
    assert_eq!(info.name, "Budget.docx");
    assert_eq!(s.stat("u", &id), Err(StoreError::NotFound));
    s.create("u", &new_id, "Taken.docx", b"", CreateMode::Exact)
        .unwrap();
    assert_eq!(
        s.rename("u", &new_id, "Taken.docx"),
        Err(StoreError::Exists)
    );
    assert_eq!(
        s.rename("u", &new_id, "a/b.docx"),
        Err(StoreError::InvalidName)
    );
}

#[test]
fn names() {
    assert!(valid_name("Report (final).docx"));
    assert!(valid_name("Zpráva.odt"));
    for bad in [
        "",
        ".x",
        "a/b",
        "a\\b",
        "a\nb",
        " a",
        "a ",
        &"x".repeat(256),
    ] {
        assert!(!valid_name(bad), "{bad:?}");
    }
}
