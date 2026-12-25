use super::*;

#[test]
fn finds_the_empty_disks_and_skips_the_mounted_root() {
    assert_eq!(
        Lsblk {
            blockdevices: targets()
        }
        .candidates(MIN_BYTES),
        vec!["/dev/vdb", "/dev/vdc", "/dev/vdd"]
    );
}

#[test]
fn excludes_removable_tiny_and_non_disk_devices() {
    let mut removable = disk("sda", 2 * gi(), vec![]);
    removable.rm = Removable(true);
    let tiny = disk("sdb", 500 * 1024 * 1024, vec![]);
    let mut loop0 = disk("loop0", 4 * gi(), vec![]);
    loop0.dev_type = "loop".into();

    let mut devs = targets();
    devs.extend([removable, tiny, loop0]);
    assert_eq!(
        Lsblk { blockdevices: devs }.candidates(MIN_BYTES),
        vec!["/dev/vdb", "/dev/vdc", "/dev/vdd"]
    );
}

#[test]
fn accepts_boolean_rm_from_modern_lsblk() {
    let json = r#"{"blockdevices":[
            {"name":"loop0","size":1876725760,"rm":false,"type":"loop","mountpoints":["/nix/.ro-store"]},
            {"name":"nvme0n1","size":512110190592,"rm":false,"type":"disk","mountpoints":[],"children":[
              {"name":"nvme0n1p1","size":512110190592,"rm":false,"type":"part","mountpoints":["/"]}]},
            {"name":"sdb","size":2000398934016,"rm":false,"type":"disk","mountpoints":[]},
            {"name":"sdc","size":2000398934016,"rm":true,"type":"disk","mountpoints":[]}]}"#;
    let out = Lsblk::parse(json).unwrap();
    assert_eq!(out.candidates(MIN_BYTES), vec!["/dev/sdb"]);
}

#[test]
fn accepts_legacy_integer_rm() {
    let json = r#"{"blockdevices":[
            {"name":"sdb","size":2000398934016,"rm":0,"type":"disk","mountpoints":[]},
            {"name":"sdc","size":2000398934016,"rm":1,"type":"disk","mountpoints":[]}]}"#;
    let out = Lsblk::parse(json).unwrap();
    assert_eq!(out.candidates(MIN_BYTES), vec!["/dev/sdb"]);
}

#[test]
fn tolerates_null_mountpoints_and_the_legacy_singular_key() {
    let json = r#"{"blockdevices":[
            {"name":"sdb","size":2000398934016,"rm":0,"type":"disk","mountpoints":[null]},
            {"name":"sdc","size":2000398934016,"rm":0,"type":"disk","mountpoint":"/boot"}]}"#;
    let out = Lsblk::parse(json).unwrap();
    // sdb's null mountpoint means "unmounted"; sdc really is mounted.
    assert_eq!(out.candidates(MIN_BYTES), vec!["/dev/sdb"]);
}
