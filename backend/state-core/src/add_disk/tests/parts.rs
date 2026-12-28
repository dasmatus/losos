use super::*;
use alloc::string::ToString;
use alloc::vec::Vec;

#[test]
fn only_plain_kernel_names_under_dev_are_valid() {
    assert!(DiskPath::is_valid("/dev/sdb"));
    assert!(DiskPath::is_valid("/dev/nvme1n1"));
    for bad in [
        "/dev/",
        "sdb",
        "/dev/../etc/passwd",
        "/dev/mapper/persist",
        "/dev/sdb1 ",
        "/dev/SDB",
        "/dev/sd-b",
        "/tmp/sdb",
    ] {
        assert!(!DiskPath::is_valid(bad), "{bad}");
    }
}

#[test]
fn confirmation_is_the_exact_disk_name() {
    assert!(DiskPath::is_confirmed("/dev/sdb", "sdb"));
    assert!(DiskPath::is_confirmed("/dev/sdb", " sdb "));
    for typed in ["", "SDB", "/dev/sdb", "sda", "sdb1", "yes"] {
        assert!(!DiskPath::is_confirmed("/dev/sdb", typed), "{typed}");
    }
}

#[test]
fn the_plan_is_pvcreate_then_vgextend_with_no_yes_flag() {
    let plan = system().plan("persist-vg", "/dev/sdb");
    assert_eq!(
        plan,
        vec![
            vec!["pvcreate", "/dev/sdb"],
            vec!["vgextend", "persist-vg", "/dev/sdb"],
        ]
    );
    assert!(plan
        .iter()
        .flatten()
        .all(|a| a != "--yes" && a != "-y" && a != "-ff"));
}

#[test]
fn parses_lsblk_in_both_boolean_spellings_and_wipefs() {
    let json = r#"{"blockdevices":[
      {"name":"/dev/sda","type":"disk","size":512110190592,"rm":false,"ro":false,"tran":"sata","fstype":null,"pttype":"gpt","mountpoints":[null],"model":"Samsung SSD","serial":"S1","children":[
        {"name":"/dev/sda1","type":"part","size":536870912,"rm":false,"ro":false,"tran":null,"fstype":"vfat","pttype":"gpt","mountpoints":["/boot"]}
      ]},
      {"name":"/dev/sdb","type":"disk","size":"1000204886016","rm":"0","ro":"0","tran":"sata","fstype":null,"pttype":null,"mountpoints":[null],"model":"WD Blue ","serial":"W2"}
    ]}"#;
    let disks = Probe::parse_all(json).unwrap();
    assert_eq!(disks.len(), 2);
    assert_eq!(
        *disks[0].children()[0].mountpoints(),
        vec![Some("/boot".to_string())]
    );
    assert_eq!(disks[1].size(), 1_000_204_886_016);
    assert!(!disks[1].rm());
    assert_eq!(system().refusal(&disks[1], &[]), None);
    assert_eq!(
        Candidate::of(&disks[1], None).model().as_deref(),
        Some("WD Blue")
    );

    assert_eq!(Signatures::parse("").unwrap(), Vec::<String>::new());
    assert_eq!(
        Signatures::parse(r#"{"signatures":[{"device":"sdb","offset":"0x438","type":"ext4"}]}"#)
            .unwrap(),
        vec!["ext4".to_string()]
    );
}
