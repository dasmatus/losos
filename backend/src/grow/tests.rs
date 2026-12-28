use super::*;

fn free(extents: u64) -> VgFree {
    VgFree {
        free_extents: extents,
        extent_bytes: 4 * 1024 * 1024,
    }
}

#[test]
fn no_free_extents_names_this_boxs_setting() {
    let err = plan_grow(free(0), None).unwrap_err();
    assert!(err.contains("no free extents"), "unhelpful message: {err}");
    assert!(err.contains("vgextend") && err.contains("fillPercent"));
}

#[test]
fn the_commands_address_disko_s_names() {
    let plan = plan_grow(free(77), Some("/etc/keys/persist-keyfile")).unwrap();
    let argv: Vec<Vec<String>> = plan.iter().map(action_argv).collect();
    assert_eq!(
        argv,
        vec![
            vec!["lvextend", "-l", "+77", "/dev/persist-vg/persist"],
            vec![
                "cryptsetup",
                "resize",
                "persist",
                "--key-file",
                "/etc/keys/persist-keyfile"
            ],
            vec!["resize2fs", "/dev/mapper/persist"],
        ]
    );
}
