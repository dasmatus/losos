use super::*;

#[test]
fn scan_picks_up_changes_made_on_disk() {
    let (_d, s) = store();
    put(&s, "keep.txt", b"k");
    let root = s.stat("alice", "").unwrap().etag;
    fs::create_dir(s.disk_path("alice", "new")).unwrap();
    fs::write(s.disk_path("alice", "new/x.txt"), b"hello").unwrap();
    assert!(s.scan("alice").unwrap() > 0);
    assert_eq!(s.stat("alice", "new/x.txt").unwrap().size, 5);
    assert_ne!(s.stat("alice", "").unwrap().etag, root);
    assert_eq!(s.stat("alice", "").unwrap().size, 6);
    fs::remove_file(s.disk_path("alice", "keep.txt")).unwrap();
    s.scan("alice").unwrap();
    assert!(s.stat("alice", "keep.txt").is_err());
    let again = s.stat("alice", "").unwrap().etag;
    assert_eq!(s.scan("alice").unwrap(), 0, "a second scan finds nothing");
    assert_eq!(s.stat("alice", "").unwrap().etag, again);
}

#[test]
fn a_home_with_files_already_on_disk_is_scanned_on_first_use() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("bob/files/Photos")).unwrap();
    fs::write(dir.path().join("bob/files/Photos/a.jpg"), b"jpeg").unwrap();
    let s = Store::open(dir.path()).unwrap();
    let root = s.ensure_home("bob").unwrap();
    assert_eq!(root.size, 4);
    let e = s.stat("bob", "Photos/a.jpg").unwrap();
    assert_eq!(e.mime, "image/jpeg");
}

#[test]
fn a_background_job_waits_for_the_servers_write() {
    let dir = tempfile::tempdir().unwrap();
    drop(Store::open(dir.path()).unwrap());
    let server = losos_db::Open::new()
        .shared()
        .at(&dir.path().join("cloud.db"))
        .unwrap();
    server.execute_batch("BEGIN IMMEDIATE").unwrap();
    let done = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(300));
        server.execute_batch("COMMIT").unwrap();
    });
    let s = Store::open_waiting(dir.path(), std::time::Duration::from_secs(5)).unwrap();
    s.ensure_home("bob").unwrap();
    done.join().unwrap();
}

#[test]
fn ids_survive_a_reopen_and_are_not_reused() {
    let dir = tempfile::tempdir().unwrap();
    let (id, instance) = {
        let s = Store::open(dir.path()).unwrap();
        s.ensure_home("alice").unwrap();
        let e = s.write_bytes("alice", "f", b"1").unwrap().entry;
        s.delete("alice", "f", None).unwrap();
        (e.id, s.instance().to_owned())
    };
    let s = Store::open(dir.path()).unwrap();
    assert_eq!(s.instance(), instance);
    let e = s.write_bytes("alice", "g", b"1").unwrap().entry;
    assert!(e.id > id);
    assert!(s.oc_id(e.id).ends_with(&instance));
    assert!(s.oc_id(e.id).starts_with("0000000"));
}

#[test]
fn favorites_search_and_recent() {
    let (_d, s) = store();
    put(&s, "Report.odt", b"r");
    put(&s, "photo.jpg", b"p");
    s.set_favorite("alice", "photo.jpg", true).unwrap();
    assert_eq!(s.favorites("alice").unwrap()[0].name, "photo.jpg");
    assert!(s.stat("alice", "photo.jpg").unwrap().favorite);
    assert_eq!(s.search("alice", "repo", 10).unwrap()[0].name, "Report.odt");
    assert_eq!(
        s.search("alice", "%", 10).unwrap(),
        [] as [crate::cloud::store::Entry; 0]
    );
    assert_eq!(s.recent("alice", 10).unwrap().len(), 2);
    assert_eq!(
        s.by_mime_prefix("alice", &["image/"], 10).unwrap()[0].name,
        "photo.jpg"
    );
    s.set_favorite("alice", "photo.jpg", false).unwrap();
    assert_eq!(
        s.favorites("alice").unwrap(),
        [] as [crate::cloud::store::Entry; 0]
    );
}

#[test]
fn versions_are_capped_and_restorable() {
    let (_d, s) = store();
    for i in 0..(VERSIONS_KEPT + 5) {
        let temp = {
            let mut t = s.temp_file("alice").unwrap();
            t.write_all(format!("v{i}").as_bytes()).unwrap();
            t
        };
        s.commit_file(
            "alice",
            "f.txt",
            temp,
            Commit {
                mtime: Some(1000 + i.signed()),
                ..Commit::default()
            },
        )
        .unwrap();
    }
    let v = s.versions("alice", "f.txt").unwrap();
    assert_eq!(v.len(), VERSIONS_KEPT);
    let e = s.stat("alice", "f.txt").unwrap();
    let oldest = v.last().unwrap().mtime;
    s.restore_version("alice", e.id, oldest).unwrap();
    assert_eq!(s.read_bytes("alice", "f.txt").unwrap(), b"v4");
}
