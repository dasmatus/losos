use super::*;

#[test]
fn explicit_unclaimed_on_disk_reads_as_claimed() {
    // Written by a build that serialised the old default on every save.
    let p = tmpdir().join("explicit-false.json");
    std::fs::write(&p, br#"{"mode":"local","sharing":false,"claimed":false}"#).unwrap();
    assert!(read_state(&p).claimed);
    std::fs::remove_file(&p).ok();
}

#[test]
fn missing_state_file_reads_as_default() {
    let p = tmpdir().join("does-not-exist.json");
    assert_eq!(read_state(&p), State::default());
}

#[test]
fn corrupt_state_file_reads_as_default_but_claimed() {
    let p = tmpdir().join("corrupt.json");
    std::fs::write(&p, b"{ this is not json").unwrap();
    assert_eq!(
        read_state(&p),
        State {
            claimed: true,
            ..State::default()
        }
    );
    std::fs::remove_file(&p).ok();
}

#[test]
fn state_round_trips_through_the_file() {
    let p = tmpdir().join("round-trip.json");
    let s = State {
        mode: Mode::Mesh,
        sharing: true,
        rebuild: Some(Rebuild {
            job: "job-7".into(),
            state: RebuildState::Building,
            progress: 0,
            message: "rebuild started".into(),
        }),
        claimed: true,
        backup_job: None,
        erase: None,
        owner: Some("matus".into()),
        managed_by: Some("http://office.local:8443".into()),
        sharing_paused_at: Some(1_700_000_000),
        edge_seen: crate::model::EdgeSeen {
            sharing: true,
            local: true,
        },
        local_sharing_paused_at: Some(1_700_000_100),
        host_name_chosen: true,
        host_name_redrawn_at: Some(1_700_000_200),
    };
    write_state(&p, &s).unwrap();
    assert_eq!(read_state(&p), s);
    std::fs::remove_file(&p).ok();
}
