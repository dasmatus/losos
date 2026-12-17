use super::{Artifact, Store};

#[test]
fn names_that_leave_the_job_directory_are_refused() {
    for name in [
        "", ".", "..", "../x", "a/b", "a\\b", ".hidden", "a\0b", "/etc",
    ] {
        assert!(!Artifact::valid_name(name), "{name:?} passed");
    }
    assert!(Artifact::valid_name("build-out_1.2"));
}

#[test]
fn put_and_path_keep_inside_the_store() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path());
    assert!(store.put(7, "../../escape", b"x", &[]).is_err());
    assert!(store.path(7, "../../escape").is_none());
    store.put(7, "out", b"x", &[]).unwrap();
    let kept = store.path(7, "out").unwrap();
    assert!(kept.starts_with(dir.path().join("artifacts").join("7")));
    assert!(!dir.path().join("escape.tar.gz").exists());
}
