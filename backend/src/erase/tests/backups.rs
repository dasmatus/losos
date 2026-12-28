use super::*;

#[test]
fn a_backup_runs_as_its_own_unit_and_is_followed_to_the_end() {
    let mut f = with_bucket();
    let out = cmd_backup_run(&mut f).unwrap();
    assert_eq!(out["job"], "job-0");
    assert_eq!(*f.units_started(), vec!["losos-backup-job-0".to_string()]);
    tick(&mut f).unwrap();
    assert!(f.state().backup_job().as_ref().unwrap().running());
    f.set_unit_poll(Poll::Done(0));
    tick(&mut f).unwrap();
    assert_eq!(
        *f.state().backup_job().as_ref().unwrap().state(),
        JobState::Done
    );
    // The repository password exists before the script needs it.
    assert!(f.recovery().writes() > 0);
}

#[test]
fn no_bucket_no_backup() {
    let mut f = FakeLosos::new();
    let err = cmd_backup_run(&mut f).unwrap_err();
    assert!(err.downcast_ref::<Invalid>().is_some());
    assert_eq!(*f.units_started(), [] as [std::string::String; 0]);
}

#[test]
fn one_job_at_a_time() {
    let mut f = with_bucket();
    cmd_backup_run(&mut f).unwrap();
    let err = cmd_backup_run(&mut f).unwrap_err();
    assert!(err.downcast_ref::<Busy>().is_some());
    let err = cmd_restore(&mut f, recovery_code()).unwrap_err();
    assert!(err.downcast_ref::<Busy>().is_some());
}

#[test]
fn a_failed_backup_says_why_in_plain_words() {
    let mut f = with_bucket();
    cmd_backup_run(&mut f).unwrap();
    f.set_backup_log("Fatal: unable to open config file: Stat: Access Denied.".into());
    f.set_unit_poll(Poll::Done(1));
    tick(&mut f).unwrap();
    let job = f.state().backup_job().as_ref().unwrap();
    assert_eq!(*job.state(), JobState::Failed);
    assert_eq!(*job.message(), "the bucket refused the keys");
}

#[test]
fn a_unit_that_never_shows_up_fails_after_the_grace() {
    let mut f = with_bucket();
    cmd_backup_run(&mut f).unwrap();
    f.set_unit_poll(Poll::Unknown);
    for _ in 0..MAX_UNKNOWN_POLLS - 1 {
        tick(&mut f).unwrap();
        assert!(f.state().backup_job().as_ref().unwrap().running());
    }
    tick(&mut f).unwrap();
    assert_eq!(
        *f.state().backup_job().as_ref().unwrap().state(),
        JobState::Failed
    );
}
