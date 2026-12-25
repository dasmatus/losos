use super::*;

#[test]
fn grow_runs_the_three_steps_in_order_and_reports_measured_sizes() {
    use crate::grow::GrowAction;
    let mut f = FakeLosos::new();
    let before = f.persist_bytes();

    let out = cmd_grow(&mut f).unwrap();

    assert_eq!(
        *f.grow_ran(),
        vec![
            GrowAction::ExtendLv { extents: 512 },
            GrowAction::ResizeLuks { key_file: None },
            GrowAction::ResizeFs,
        ]
    );
    // Reported from two measurements, not from "the commands exited 0".
    assert_eq!(out["grew"], true);
    assert_eq!(out["beforeBytes"], before);
    assert_eq!(out["afterBytes"], f.persist_bytes());
    assert_eq!(out["claimedBytes"], 512u64 * 4 * 1024 * 1024);
}

#[test]
fn storage_reports_the_reserve_and_reads_zero_after_a_grow() {
    // The Storage pane disables "Use reserve" from this reading, so it
    // must say 0 once a grow has spent the reserve, in any tab.
    let mut f = FakeLosos::new();
    let out = cmd_storage(&mut f).unwrap();
    assert_eq!(out["reserveBytes"], 512u64 * 4 * 1024 * 1024);
    assert_eq!(out["totalBytes"], f.persist_bytes());
    assert_eq!(out["usedBytes"], f.persist_used_bytes());
    cmd_grow(&mut f).unwrap();
    let out = cmd_storage(&mut f).unwrap();
    assert_eq!(out["reserveBytes"], 0);
    assert_eq!(out["totalBytes"], f.persist_bytes());
}

fn with_disks() -> FakeLosos {
    let mut f = FakeLosos::new();
    let disk = |path: &str| {
        crate::add_disk::Probe::default()
            .with_path(path.into())
            .with_kind("disk".into())
            .with_size(500 << 30)
            .with_tran(Some("sata".into()))
    };
    let mut sda = disk("/dev/sda");
    sda.set_pttype(Some("gpt".into()));
    let mut sdc = disk("/dev/sdc");
    sdc.set_fstype(Some("ext4".into()));
    f.set_disks(vec![sda, disk("/dev/sdb"), sdc, disk("/dev/sdd")]);
    f.disk_sigs_mut()
        .insert("/dev/sdd".into(), vec!["zfs_member".into()]);
    f.system_mut().set_disks(vec!["/dev/sda".into()]);
    f.system_mut().set_transports(vec![Some("sata".into())]);
    f
}

#[test]
fn disks_lists_every_disk_and_offers_only_the_blank_one() {
    let mut f = with_disks();
    let out = cmd_disks(&mut f).unwrap();
    let rows = out["disks"].as_array().unwrap();
    let blank: Vec<_> = rows
        .iter()
        .filter(|r| r["blank"] == true)
        .map(|r| r["path"].clone())
        .collect();
    assert_eq!(blank, vec![json!("/dev/sdb")]);
    assert_eq!(rows[0]["refusal"]["code"], "systemDisk");
    assert_eq!(rows[2]["refusal"]["code"], "signature");
    assert_eq!(
        rows[3]["refusal"]["code"], "signature",
        "wipefs's finding counts"
    );
    assert!(rows[3]["reason"].as_str().unwrap().contains("zfs_member"));
    assert!(f.add_disk_ran().is_empty(), "listing writes nothing");
}

#[test]
fn add_disk_runs_pvcreate_then_vgextend_then_grows() {
    let mut f = with_disks();
    let out = cmd_add_disk(&mut f, "/dev/sdb", "sdb").unwrap();
    assert_eq!(out["added"], "/dev/sdb");
    assert_eq!(
        *f.add_disk_ran(),
        vec![
            vec!["pvcreate".to_string(), "/dev/sdb".to_string()],
            vec![
                "vgextend".to_string(),
                "persist-vg".to_string(),
                "/dev/sdb".to_string()
            ],
        ]
    );
    assert_eq!(f.grow_ran().len(), 3, "the ordinary grow follows");
}

#[test]
fn add_disk_refuses_without_writing_anything() {
    let cases: &[(&str, &str, &str)] = &[
        ("/dev/sda", "sda", "already runs from"),
        ("/dev/sdc", "sdc", "ext4"),
        ("/dev/sdd", "sdd", "zfs_member"),
        ("/dev/sdb", "sda", "type the disk's name"),
        ("/dev/sdb", "", "type the disk's name"),
        ("/dev/sdb", "/dev/sdb", "type the disk's name"),
        ("/dev/sde", "sde", "not connected"),
        ("/dev/../sdb", "sdb", "not a disk's device path"),
        ("/dev/mapper/persist", "persist", "not a disk's device path"),
    ];
    for (path, typed, says) in cases {
        let mut f = with_disks();
        let err = cmd_add_disk(&mut f, path, typed).unwrap_err();
        assert!(
            err.downcast_ref::<crate::add_disk::Invalid>().is_some(),
            "{path}: a 400, not a 500: {err:#}"
        );
        assert!(err.to_string().contains(says), "{path} {typed}: {err}");
        assert!(f.add_disk_ran().is_empty(), "{path}: nothing ran");
        assert!(f.grow_ran().is_empty(), "{path}: no grow");
    }
}

#[test]
fn add_disk_rechecks_a_disk_that_changed_since_the_list() {
    let mut f = with_disks();
    assert_eq!(cmd_disks(&mut f).unwrap()["disks"][1]["blank"], true);
    // Someone formatted it in the meantime.
    f.disk_sigs_mut()
        .insert("/dev/sdb".into(), vec!["ntfs".into()]);
    assert!(cmd_add_disk(&mut f, "/dev/sdb", "sdb").is_err());
    assert_eq!(f.add_disk_ran().len(), 0);
}

#[test]
fn add_disk_refuses_during_an_erase() {
    let mut f = with_disks();
    f.state_mut().set_erase(Some(
        losos_state_core::erase::Erase::build()
            .phase(crate::erase::Phase::Waiting)
            .backup(false)
            .started_at(0)
            .deadline(None)
            .job(None)
            .message(String::new())
            .outside(crate::erase::Outside::default())
            .done(),
    ));
    assert!(cmd_add_disk(&mut f, "/dev/sdb", "sdb").is_err());
    assert_eq!(f.add_disk_ran().len(), 0);
}

#[test]
fn grow_refuses_when_there_is_nothing_to_grow_into() {
    let mut f = FakeLosos::new();
    f.set_vg_free_extents(0);
    let err = cmd_grow(&mut f).unwrap_err().to_string();
    assert!(err.contains("no free extents"), "unhelpful: {err}");
    // And nothing was run — a failed grow must not leave the LV extended
    // with the filesystem unaware of it.
    assert_eq!(*f.grow_ran(), [] as [losos_grow::GrowAction; 0]);
}
