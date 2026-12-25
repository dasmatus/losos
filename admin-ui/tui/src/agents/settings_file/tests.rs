#![cfg(unix)]

use super::SettingsFile;
use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

struct Mode;

impl Mode {
    fn of(path: &Path) -> u32 {
        std::fs::metadata(path).unwrap().permissions().mode() & 0o777
    }
}

#[test]
fn the_file_beside_a_private_one_is_private_before_it_holds_anything() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("agent.json");
    std::fs::write(&path, "{}").unwrap();
    std::fs::set_permissions(&path, Permissions::from_mode(0o600)).unwrap();
    let (temp, _file) = SettingsFile::beside(&path).unwrap();
    assert_eq!(std::fs::read(&temp).unwrap(), b"");
    assert_eq!(Mode::of(&temp), 0o600);
    let (again, _file) = SettingsFile::beside(&path).unwrap();
    assert_ne!(temp, again);
}

#[test]
fn a_replaced_file_keeps_its_permissions_and_leaves_nothing_beside_it() {
    let dir = tempfile::tempdir().unwrap();
    for mode in [0o600, 0o644] {
        let path = dir.path().join("agent.json");
        std::fs::write(&path, "old").unwrap();
        std::fs::set_permissions(&path, Permissions::from_mode(mode)).unwrap();
        SettingsFile::write(&path, "new").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "new");
        assert_eq!(Mode::of(&path), mode);
    }
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}
