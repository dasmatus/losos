use super::*;
use alloc::vec;

mod parts;
mod unfinished;

fn disk(path: &str) -> Probe {
    Probe::default()
        .with_path(path.into())
        .with_kind("disk".into())
        .with_size(500 << 30)
        .with_tran(Some("sata".into()))
}

fn system() -> System {
    System::default()
        .with_disks(vec!["/dev/sda".into()])
        .with_transports(vec![Some("sata".into())])
}

#[test]
fn a_blank_fixed_disk_of_the_same_kind_is_offered() {
    assert_eq!(system().refusal(&disk("/dev/sdb"), &[]), None);
}

#[test]
fn the_system_disk_is_refused_even_when_it_looks_blank() {
    assert_eq!(
        system().refusal(&disk("/dev/sda"), &[]),
        Some(Refusal::SystemDisk)
    );
}

#[test]
fn partitions_a_table_a_filesystem_and_any_signature_are_refused() {
    let mut d = disk("/dev/sdb");
    d.set_children(vec![Probe::default()
        .with_path("/dev/sdb1".into())
        .with_kind("part".into())]);
    assert_eq!(system().refusal(&d, &[]), Some(Refusal::Partitions));

    let mut d = disk("/dev/sdb");
    d.set_pttype(Some("gpt".into()));
    assert_eq!(
        system().refusal(&d, &[]),
        Some(Refusal::PartitionTable {
            table: "gpt".into()
        })
    );

    for fs in ["ext4", "LVM2_member", "crypto_LUKS", "linux_raid_member"] {
        let mut d = disk("/dev/sdb");
        d.set_fstype(Some(fs.into()));
        assert_eq!(
            system().refusal(&d, &[]),
            Some(Refusal::Signature { found: fs.into() }),
            "{fs}"
        );
    }

    // A signature lsblk does not report, found by wipefs.
    assert_eq!(
        system().refusal(&disk("/dev/sdb"), &["zfs_member".into()]),
        Some(Refusal::Signature {
            found: "zfs_member".into()
        })
    );
}

#[test]
fn a_mounted_disk_or_partition_is_refused() {
    let mut d = disk("/dev/sdb");
    d.set_mountpoints(vec![Some("/mnt".into())]);
    assert_eq!(
        system().refusal(&d, &[]),
        Some(Refusal::Mounted { at: "/mnt".into() })
    );
    let mut d = disk("/dev/sdb");
    d.set_children(vec![Probe::default()
        .with_path("/dev/sdb1".into())
        .with_kind("part".into())
        .with_mountpoints(vec![None, Some("/media/x".into())])]);
    assert_eq!(
        system().refusal(&d, &[]),
        Some(Refusal::Mounted {
            at: "/media/x".into()
        })
    );
}

#[test]
fn read_only_removable_usb_small_and_other_transports_are_refused() {
    let mut d = disk("/dev/sdb");
    d.set_ro(true);
    assert_eq!(system().refusal(&d, &[]), Some(Refusal::ReadOnly));
    let mut d = disk("/dev/sdb");
    d.set_tran(Some("usb".into()));
    assert_eq!(system().refusal(&d, &[]), Some(Refusal::Usb));
    let mut d = disk("/dev/sdb");
    d.set_rm(true);
    assert_eq!(system().refusal(&d, &[]), Some(Refusal::Removable));
    let mut d = disk("/dev/sdb");
    d.set_size((1 << 30) - 1);
    assert_eq!(system().refusal(&d, &[]), Some(Refusal::TooSmall));
    let mut d = disk("/dev/nvme1n1");
    d.set_tran(Some("nvme".into()));
    assert_eq!(system().refusal(&d, &[]), Some(Refusal::OtherTransport));
}

#[test]
fn loops_roms_and_partitions_are_not_disks() {
    for kind in ["loop", "rom", "part", "crypt", "lvm"] {
        let mut d = disk("/dev/x");
        d.set_kind(kind.into());
        assert_eq!(system().refusal(&d, &[]), Some(Refusal::NotADisk), "{kind}");
    }
}
