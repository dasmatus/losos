use super::*;
mod siblings;

fn store() -> (assert_fs::TempDir, DirStore) {
    let dir = assert_fs::TempDir::new().unwrap();
    std::fs::create_dir(dir.path().join("Work")).unwrap();
    std::fs::write(dir.path().join("Work/Plan.docx"), b"v1").unwrap();
    let s = DirStore::new(dir.path());
    (dir, s)
}

#[test]
fn ids_name_files_under_the_folder_and_nothing_else() {
    let (dir, s) = store();
    let id = DirStore::id_for("Work/Plan.docx");
    assert_eq!(s.read("u", &id).unwrap(), b"v1");
    std::fs::write(dir.path().join("Work/.hidden.docx"), b"x").unwrap();
    for bad in [
        "../etc/passwd",
        "/etc/passwd",
        "Work/../Work/Plan.docx",
        "Work",
        "Work/.hidden.docx",
        "",
    ] {
        let err = s.read("u", &DirStore::id_for(bad));
        assert_eq!(err, Err(StoreError::NotFound), "{bad}");
    }
    assert_eq!(s.read("u", "zz"), Err(StoreError::NotFound));
    assert_eq!(s.read("u", "abc"), Err(StoreError::NotFound));
}

#[test]
fn the_list_is_every_plain_file_with_its_folder() {
    let (dir, store) = store();
    std::fs::create_dir_all(dir.path().join("Trips/2026")).unwrap();
    std::fs::create_dir_all(dir.path().join(".hidden")).unwrap();
    std::fs::write(dir.path().join("budget.ods"), b"x").unwrap();
    std::fs::write(dir.path().join("Trips/2026/Trip plan.odt"), b"yy").unwrap();
    std::fs::write(dir.path().join(".hidden/secret.odt"), b"z").unwrap();
    std::fs::write(dir.path().join(".dot.odt"), b"z").unwrap();
    std::os::unix::fs::symlink("/etc/passwd", dir.path().join("link.odt")).unwrap();

    let list = store.list().unwrap();
    let seen: Vec<_> = list
        .iter()
        .map(|l| (l.folder.as_str(), l.info.name.as_str(), l.info.size))
        .collect();
    // store() starts with Work/Plan.docx.
    assert_eq!(
        seen,
        [
            ("", "budget.ods", 1),
            ("Trips/2026", "Trip plan.odt", 2),
            ("Work", "Plan.docx", 2)
        ]
    );
    let trip = &list[1];
    assert_eq!(trip.id, DirStore::id_for("Trips/2026/Trip plan.odt"));
    assert_eq!(store.stat("u", &trip.id).unwrap().name, "Trip plan.odt");
}

#[test]
fn a_symlink_out_of_the_folder_is_not_a_file() {
    let (dir, s) = store();
    std::os::unix::fs::symlink("/etc/hostname", dir.path().join("Work/link.docx")).unwrap();
    assert_eq!(
        s.read("u", &DirStore::id_for("Work/link.docx")),
        Err(StoreError::NotFound)
    );
}

#[test]
fn a_symlinked_folder_out_of_the_folder_is_not_a_way_in() {
    let (dir, s) = store();
    let outside = assert_fs::TempDir::new().unwrap();
    std::fs::write(outside.path().join("secret.docx"), b"no").unwrap();
    std::os::unix::fs::symlink(outside.path(), dir.path().join("Out")).unwrap();
    let id = DirStore::id_for("Out/secret.docx");
    assert_eq!(s.read("u", &id), Err(StoreError::NotFound));
    assert_eq!(s.write("u", &id, b"x"), Err(StoreError::NotFound));
    assert_eq!(
        s.create("u", &id, "new.docx", b"x", CreateMode::Unique),
        Err(StoreError::NotFound)
    );
    assert_eq!(
        std::fs::read(outside.path().join("secret.docx")).unwrap(),
        b"no"
    );
    assert!(!outside.path().join("new.docx").exists());
}

#[test]
fn a_write_changes_the_version_and_leaves_no_temporary_file() {
    let (dir, s) = store();
    let id = DirStore::id_for("Work/Plan.docx");
    let before = s.stat("u", &id).unwrap();
    let after = s.write("u", &id, b"version two").unwrap();
    assert_ne!(before.version, after.version);
    assert_eq!(after.size, 11);
    assert_eq!(s.read("u", &id).unwrap(), b"version two");
    let names: Vec<_> = std::fs::read_dir(dir.path().join("Work"))
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, vec![std::ffi::OsString::from("Plan.docx")]);
}

#[test]
fn a_read_only_file_is_not_writable() {
    let (dir, s) = store();
    let path = dir.path().join("Work/Plan.docx");
    let mut perms = std::fs::metadata(&path).unwrap().permissions();
    perms.set_readonly(true);
    std::fs::set_permissions(&path, perms).unwrap();
    let id = DirStore::id_for("Work/Plan.docx");
    assert!(!s.stat("u", &id).unwrap().writable);
    assert_eq!(s.write("u", &id, b"x"), Err(StoreError::Forbidden));
}
