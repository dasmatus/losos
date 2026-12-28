use super::EdgePathFiles;
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;

/// What `systemctl` answered: a wait status holds the exit code above the
/// signal's byte.
fn exited(code: i32) -> ExitStatus {
    ExitStatus::from_raw(code << 8)
}

#[test]
fn a_box_without_the_units_keeps_what_the_scan_found() {
    assert!(EdgePathFiles::told(exited(0)));
    assert!(EdgePathFiles::told(exited(5)));
}

#[test]
fn a_systemctl_that_did_not_finish_is_asked_again() {
    assert!(!EdgePathFiles::told(exited(1)));
    assert!(!EdgePathFiles::told(ExitStatus::from_raw(15)));
}
