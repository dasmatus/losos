//! The folders of a service's volumes.

use super::ServiceData;
use std::os::unix::fs::{symlink, PermissionsExt};

#[test]
fn a_volume_is_a_folder_in_the_services_own_and_never_a_link_out_of_it() {
    let home = tempfile::tempdir().unwrap();
    let data = home.path().join("ins-1");
    std::fs::create_dir(&data).unwrap();
    let dir = |name: &str| data.join(name).display().to_string();
    let make = |dirs: &[String]| ServiceData::new(&data, None).make(dirs);

    make(&[data.display().to_string(), dir("cache")]).unwrap();
    let mode = std::fs::metadata(data.join("cache")).unwrap().permissions();
    assert_eq!(mode.mode() & 0o777, 0o777);
    make(&[dir("cache")]).unwrap();

    symlink(home.path(), data.join("out")).unwrap();
    assert!(make(&[dir("out")]).is_err());
    assert!(make(&["/etc".into()]).is_err());
}
