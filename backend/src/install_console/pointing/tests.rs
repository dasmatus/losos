use super::DriveLinks;

#[test]
fn a_second_run_points_at_the_disk_it_was_given() {
    let folder = tempfile::tempdir().unwrap();
    let link = folder.path().join("drives/drive0");
    let name = link.display().to_string();
    for disk in ["/dev/sda", "/dev/sdb"] {
        DriveLinks::make(&[(name.clone(), disk.into())]).unwrap();
        assert_eq!(
            std::fs::read_link(&link).unwrap(),
            std::path::Path::new(disk)
        );
    }
}
