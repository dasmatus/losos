use super::*;
use crate::cloud::Config;
mod database;
mod trash;

#[test]
fn a_nextcloud_folder_moves_in_and_clashes_keep_both() {
    let data = tempfile::tempdir().unwrap();
    let root = tempfile::tempdir().unwrap();
    let nc = data.path().join("notshared/files");
    fs::create_dir_all(nc.join("Photos")).unwrap();
    fs::write(nc.join("Photos/a.jpg"), b"jpeg").unwrap();
    fs::write(nc.join("notes.txt"), b"from nc").unwrap();
    fs::create_dir_all(data.path().join("appdata_oc123")).unwrap();
    let cloud = Cloud::open(root.path(), Config::default()).unwrap();
    cloud.store.ensure_home("notshared").unwrap();
    cloud
        .store
        .write_bytes("notshared", "notes.txt", b"ours")
        .unwrap();
    let r = nextcloud(&cloud, data.path()).unwrap();
    assert_eq!(r.len(), 1);
    assert_eq!(
        cloud.store.read_bytes("notshared", "notes.txt").unwrap(),
        b"ours"
    );
    assert_eq!(
        cloud
            .store
            .read_bytes("notshared", "notes (from Nextcloud).txt")
            .unwrap(),
        b"from nc"
    );
    assert_eq!(
        cloud.store.stat("notshared", "Photos/a.jpg").unwrap().size,
        4
    );
    assert!(!nc.join("Photos/a.jpg").exists(), "moved, not copied");
}

#[test]
fn links_move_in_never_and_a_link_at_the_name_is_not_gone_through() {
    let data = tempfile::tempdir().unwrap();
    let root = tempfile::tempdir().unwrap();
    let nc = data.path().join("notshared/files");
    fs::create_dir_all(&nc).unwrap();
    std::os::unix::fs::symlink("/etc/hostname", nc.join("link.txt")).unwrap();
    // A link at a name in the home: the Nextcloud file goes beside it.
    let home = root.path().join("notshared/files");
    fs::create_dir_all(&home).unwrap();
    std::os::unix::fs::symlink("/etc/hostname", home.join("taken.txt")).unwrap();
    fs::write(nc.join("taken.txt"), b"from nc").unwrap();
    let cloud = Cloud::open(root.path(), Config::default()).unwrap();
    let r = nextcloud(&cloud, data.path()).unwrap();
    assert_eq!(r.len(), 1);
    // The home's link still is a link to where it pointed.
    let taken = home.join("taken.txt");
    assert!(
        fs::symlink_metadata(&taken)
            .unwrap()
            .file_type()
            .is_symlink(),
        "the home's link was not replaced"
    );
    // The Nextcloud link did not move in at all.
    assert!(
        fs::symlink_metadata(nc.join("link.txt"))
            .unwrap()
            .file_type()
            .is_symlink(),
        "the Nextcloud link was left where it was"
    );
    // The clash landed beside the link, as a plain file.
    let beside = home.join("taken (from Nextcloud).txt");
    assert_eq!(fs::read(&beside).unwrap(), b"from nc");
    assert!(!fs::symlink_metadata(&beside)
        .unwrap()
        .file_type()
        .is_symlink());
}

fn hex(t: &str) -> String {
    format!("\\x{}", crate::cloud::util::hex(t.as_bytes()))
}
