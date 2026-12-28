//! Folders, symlinks, renames and deletions, and paths that lead out.

use std::fs::{self, Permissions};
use std::os::unix::fs::{symlink, PermissionsExt as _};

use losos_t3_core::{FilePath, Gone, Kind, Put, Stamp};

use super::pair::Pair;
use crate::files::spot::Spot;

#[tokio::test]
async fn folders_come_with_what_is_in_them() {
    let mut pair = Pair::new();
    fs::create_dir_all(pair.on_worker("a/b/c")).unwrap();
    fs::write(pair.on_worker("a/b/c/file"), "1").unwrap();
    fs::create_dir(pair.on_worker("empty")).unwrap();
    pair.edge_catches_up();
    assert_eq!(fs::read(pair.on_edge("a/b/c/file")).unwrap(), b"1");
    assert!(pair.on_edge("empty").is_dir());
    // The new folders are watched too.
    fs::write(pair.on_worker("a/b/c/file"), "22").unwrap();
    pair.edge_catches_up();
    assert_eq!(fs::read(pair.on_edge("a/b/c/file")).unwrap(), b"22");
    assert!(pair.is_quiet());
}

#[tokio::test]
async fn deletions_and_renames_arrive() {
    let mut pair = Pair::new();
    fs::create_dir_all(pair.on_edge("old/deep")).unwrap();
    fs::write(pair.on_edge("old/deep/file"), "1").unwrap();
    fs::write(pair.on_edge("gone"), "1").unwrap();
    pair.worker_catches_up();
    fs::remove_file(pair.on_worker("gone")).unwrap();
    fs::rename(pair.on_worker("old"), pair.on_worker("new")).unwrap();
    pair.edge_catches_up();
    assert!(!pair.on_edge("gone").exists());
    assert!(!pair.on_edge("old").exists());
    assert_eq!(fs::read(pair.on_edge("new/deep/file")).unwrap(), b"1");
    assert!(pair.is_quiet());
    // The moved folder is watched under its new name.
    fs::write(pair.on_worker("new/deep/file"), "22").unwrap();
    pair.edge_catches_up();
    assert_eq!(fs::read(pair.on_edge("new/deep/file")).unwrap(), b"22");
}

#[tokio::test]
async fn one_kind_takes_the_place_of_another() {
    let mut pair = Pair::new();
    fs::create_dir(pair.on_worker("thing")).unwrap();
    fs::write(pair.on_worker("thing/inside"), "1").unwrap();
    pair.edge_catches_up();
    fs::remove_dir_all(pair.on_worker("thing")).unwrap();
    fs::write(pair.on_worker("thing"), "file").unwrap();
    pair.edge_catches_up();
    assert_eq!(fs::read(pair.on_edge("thing")).unwrap(), b"file");
    fs::remove_file(pair.on_worker("thing")).unwrap();
    fs::create_dir(pair.on_worker("thing")).unwrap();
    fs::write(pair.on_worker("thing/inside"), "2").unwrap();
    pair.edge_catches_up();
    assert_eq!(fs::read(pair.on_edge("thing/inside")).unwrap(), b"2");
    assert!(pair.is_quiet());
}

#[tokio::test]
async fn a_symlink_stays_one_and_is_never_followed() {
    let mut pair = Pair::new();
    let outside = pair.on_edge("../../outside");
    fs::create_dir(&outside).unwrap();
    symlink("../../outside", pair.on_worker("link")).unwrap();
    pair.edge_catches_up();
    let link = fs::read_link(pair.on_edge("link")).unwrap();
    assert_eq!(link.to_str(), Some("../../outside"));
    // A file through it goes nowhere, whoever says so.
    let stamp = Stamp::new(
        0o644,
        Kind::File {
            size: 0,
            changed: 1,
        },
    );
    let put = Put::new(Pair::path("work/link/file"), None, stamp, true);
    let _ = pair.edge_mut().put(put);
    let end = losos_t3_core::Reading::default().end().digest();
    let _ = pair.edge_mut().piece(losos_t3_core::Piece::End(end));
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);
    assert!(pair.on_edge("link").is_symlink());
}

#[tokio::test]
async fn a_link_can_turn_to_somewhere_else() {
    let mut pair = Pair::new();
    symlink("one", pair.on_edge("link")).unwrap();
    pair.worker_catches_up();
    fs::remove_file(pair.on_edge("link")).unwrap();
    symlink("two", pair.on_edge("link")).unwrap();
    pair.worker_catches_up();
    let link = fs::read_link(pair.on_worker("link")).unwrap();
    assert_eq!(link.to_str(), Some("two"));
}

#[tokio::test]
async fn a_path_outside_the_folders_ends_the_session() {
    let mut pair = Pair::new();
    for path in ["/etc/passwd", "/home/coder/.bashrc", "/home/coder/workshop"] {
        let path = FilePath::new(path).unwrap();
        let put = Put::new(path.clone(), None, Stamp::new(0o755, Kind::Folder), true);
        assert!(pair.edge_mut().put(put.clone()).is_err());
        assert!(pair.worker_mut().put(put).is_err());
        assert!(pair.edge_mut().gone(&Gone::new(path, None)).is_err());
    }
}

/// Another session may have put a symlink there a moment ago.
#[test]
fn making_a_folder_does_not_change_the_mode_of_what_a_symlink_names() {
    let name = format!("losos-t3-mode-{}", std::process::id());
    let place = std::env::temp_dir().join(name);
    fs::create_dir_all(place.join("own")).unwrap();
    fs::set_permissions(place.join("own"), Permissions::from_mode(0o700)).unwrap();
    symlink("own", place.join("link")).unwrap();
    let folder = fs::File::open(&place).unwrap();
    let spot = Spot::new(folder.into(), "link".into());
    assert!(spot.make_folder(0o777).is_err());
    let mode = fs::metadata(place.join("own")).unwrap().permissions();
    assert_eq!(mode.mode() & 0o777, 0o700);
    fs::remove_dir_all(&place).unwrap();
}
