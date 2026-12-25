use super::*;
use alloc::string::ToString;

struct Disk;

impl Disk {
    fn labelled() -> Probe {
        Probe::default()
            .with_path("/dev/sdb".into())
            .with_kind("disk".into())
            .with_size(500 << 30)
            .with_fstype(Some("LVM2_member".into()))
    }

    fn system(unused: &[&str]) -> System {
        System::build()
            .disks(vec!["/dev/sda".into()])
            .transports(vec![None])
            .unused(unused.iter().map(ToString::to_string).collect())
            .done()
    }
}

#[test]
fn a_labelled_disk_in_no_group_is_offered_and_only_joined() {
    let system = Disk::system(&["/dev/sdb"]);
    let found = ["LVM2_member".to_string()];
    assert_eq!(system.refusal(&Disk::labelled(), &found), None);
    assert_eq!(
        system.plan("persist-vg", "/dev/sdb"),
        vec![vec!["vgextend", "persist-vg", "/dev/sdb"]]
    );
}

#[test]
fn an_lvm_disk_of_some_group_stays_refused() {
    let system = Disk::system(&["/dev/sdc"]);
    let refusal = system.refusal(&Disk::labelled(), &[]);
    assert!(matches!(refusal, Some(Refusal::Signature { .. })));
    assert_eq!(system.plan("persist-vg", "/dev/sdb").len(), 2);
}

#[test]
fn any_other_signature_beside_the_label_still_refuses() {
    let system = Disk::system(&["/dev/sdb"]);
    let found = ["LVM2_member".to_string(), "ext4".to_string()];
    assert_eq!(
        system.refusal(&Disk::labelled(), &found),
        Some(Refusal::Signature {
            found: "ext4".into()
        })
    );
}
