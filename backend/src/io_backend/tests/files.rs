use super::*;

#[test]
fn join_under_refuses_traversal_and_absolute_paths() {
    let dir = tmpdir();
    let root = std::fs::canonicalize(&dir).unwrap();
    for bad in [
        "../escaped.json",
        "/etc/passwd",
        "foo/../../etc/passwd",
        "foo/./bar",
        "foo/../bar",
        "",
    ] {
        assert!(
            Confined::join_under(&dir, Path::new(bad)).is_err(),
            "accepted {bad:?}"
        );
    }
    let nested = Confined::join_under(&dir, Path::new("nested/file.json")).unwrap();
    assert!(
        nested.starts_with(&root),
        "{} left {}",
        nested.display(),
        root.display()
    );
    atomic_write(&nested, b"ok").unwrap();
    assert_eq!(std::fs::read_to_string(&nested).unwrap(), "ok");
    assert!(atomic_write(&dir.join("..").join("escaped.json"), b"no").is_err());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn atomic_write_creates_parents_and_leaves_no_temp_file() {
    let dir = tmpdir().join("nested/deeper");
    let target = dir.join("state.json");
    atomic_write(&target, b"hello").unwrap();
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "hello");
    let strays: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| e.file_name().to_string_lossy().contains("tmp"))
        .collect();
    assert!(strays.is_empty(), "temp file left behind: {strays:?}");
    std::fs::remove_dir_all(tmpdir()).ok();
}

#[test]
fn state_file_from_before_the_claim_flag_reads_as_claimed() {
    let p = tmpdir().join("pre-claim.json");
    std::fs::write(&p, br#"{"mode":"local","sharing":false}"#).unwrap();
    assert!(read_state(&p).claimed());
    std::fs::remove_file(&p).ok();
}

#[test]
fn an_owned_file_is_owned_through_the_fd_and_never_follows_a_symlink() {
    use std::os::unix::fs::MetadataExt;
    let dir = tmpdir().join("stage");
    std::fs::create_dir_all(&dir).unwrap();
    let victim = dir.join("victim");
    std::fs::write(&victim, b"untouched").unwrap();
    let staged = dir.join(".losos-setpass");
    // What whoever can write the directory would plant: the name already
    // pointing at a file they must not get.
    std::os::unix::fs::symlink(&victim, &staged).unwrap();
    let uid = std::fs::metadata(&dir).unwrap().uid();
    write_atomically(&staged, b"pw", 0o600, 0o700, Some(uid)).unwrap();
    let meta = std::fs::symlink_metadata(&staged).unwrap();
    assert!(
        meta.file_type().is_file(),
        "the symlink was replaced, not followed"
    );
    assert_eq!(meta.uid(), uid);
    assert_eq!(meta.mode() & 0o777, 0o600);
    assert_eq!(std::fs::read(&staged).unwrap(), b"pw");
    assert_eq!(std::fs::read(&victim).unwrap(), b"untouched");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn unreadable_state_path_reads_as_claimed() {
    // A directory where the file should be: read fails, but not NotFound.
    let p = tmpdir().join("state-is-a-dir.json");
    std::fs::create_dir_all(&p).unwrap();
    assert!(read_state(&p).claimed());
    std::fs::remove_dir_all(&p).ok();
}

#[test]
fn dangling_state_symlink_reads_as_claimed() {
    let dir = tmpdir().join("dangling");
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("state.json");
    std::os::unix::fs::symlink(dir.join("nowhere.json"), &p).unwrap();
    assert!(read_state(&p).claimed());
    std::fs::remove_dir_all(&dir).ok();
}
