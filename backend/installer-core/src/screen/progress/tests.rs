use super::{Progress, Row, Step};
use alloc::vec;

#[test]
fn progress_marks_done_current_and_waiting_steps() {
    let rows = Progress {
        steps: vec![Step::download(), Step::disks(), Step::seal()],
        current: 1,
        drives: vec!["/dev/vdb".into(), "/dev/vdc".into()],
        tpm: true,
        network_wait: None,
        activity: None,
    }
    .rows(Some("http://box.local"));
    assert_eq!(rows[1], Row::Muted("Onto /dev/vdb, /dev/vdc".into()));
    assert_eq!(rows[3], Row::Plain("✓  Download LosOS".into()));
    assert_eq!(
        rows[4],
        Row::Current("Erasing and encrypting the disks".into())
    );
    assert_eq!(
        rows[5],
        Row::Muted("Seal the disk key to the TPM chip".into())
    );
    assert_eq!(
        rows[6],
        Row::Muted("Watch in a browser: http://box.local".into())
    );
    assert!(!rows.iter().any(|row| matches!(row, Row::Warn(_))));
}

#[test]
fn progress_says_when_it_waits_for_a_network_and_when_there_is_no_tpm() {
    let rows = Progress {
        steps: vec![Step::download()],
        current: 0,
        drives: vec!["/dev/sda".into()],
        tpm: false,
        network_wait: Some(12),
        activity: Some("Resolving github.com".into()),
    }
    .rows(None);
    assert!(rows.contains(&Row::Warn("No network yet (12 s)".into())));
    assert!(rows.contains(&Row::Strong("Now: Resolving github.com".into())));
    assert!(rows.contains(&Row::Warn("No TPM chip holds the disk key.".into())));
}
