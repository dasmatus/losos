use super::*;

#[test]
fn an_erase_with_a_backup_waits_for_it_then_counts_down() {
    let mut f = with_bucket();
    f.set_clock(1000);
    cmd_erase(&mut f, true).unwrap();
    assert_eq!(phase(&f), Some(Phase::BackingUp));
    tick(&mut f).unwrap();
    assert_eq!(phase(&f), Some(Phase::BackingUp));
    f.set_clock(1300);
    f.set_unit_poll(Poll::Done(0));
    tick(&mut f).unwrap();
    assert_eq!(phase(&f), Some(Phase::Waiting));
    // The countdown starts when the backup is safe, not when asked.
    assert_eq!(
        f.state().erase().as_ref().unwrap().deadline(),
        Some(1300 + 900)
    );
    f.set_clock(1300 + 899);
    tick(&mut f).unwrap();
    assert_eq!(phase(&f), Some(Phase::Waiting));
    assert!(
        f.market_ops().is_empty(),
        "nothing outside changes during the countdown"
    );
    assert!(!f.rebooted());
}

#[test]
fn a_failed_backup_erases_nothing() {
    let mut f = with_bucket();
    cmd_erase(&mut f, true).unwrap();
    f.set_unit_poll(Poll::Done(3));
    tick(&mut f).unwrap();
    assert_eq!(phase(&f), Some(Phase::Failed));
    for _ in 0..5 {
        *f.clock_mut() += 10_000;
        tick(&mut f).unwrap();
    }
    assert_eq!(phase(&f), Some(Phase::Failed));
    assert_eq!(*f.market_ops(), [] as [crate::market::Op; 0]);
    assert!(!f.rebooted() && !f.spawned());
    // Dismissing it clears it.
    cmd_erase_cancel(&mut f).unwrap();
    assert_eq!(phase(&f), None);
}

#[test]
fn an_erase_without_a_bucket_must_say_so() {
    let mut f = FakeLosos::new();
    assert!(cmd_erase(&mut f, true)
        .unwrap_err()
        .downcast_ref::<Invalid>()
        .is_some());
    cmd_erase(&mut f, false).unwrap();
    assert_eq!(phase(&f), Some(Phase::Waiting));
}

#[test]
fn cancelling_during_the_backup_stops_the_unit_and_leaves_no_trace() {
    let mut f = with_bucket();
    cmd_erase(&mut f, true).unwrap();
    cmd_erase_cancel(&mut f).unwrap();
    assert_eq!(phase(&f), None);
    assert_eq!(*f.units_stopped(), vec!["losos-backup-job-0".to_string()]);
    assert_eq!(
        *f.state().backup_job().as_ref().unwrap().state(),
        JobState::Cancelled
    );
    tick(&mut f).unwrap();
    assert!(f.market_ops().is_empty() && !f.rebooted());
}
