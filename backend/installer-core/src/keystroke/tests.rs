use super::{KeyWait, WaitStep};
use core::time::Duration;

#[test]
fn it_ticks_once_a_second_then_takes_the_watch_back_and_ends() {
    let mut wait = KeyWait::new(Some(Duration::from_secs(2)));
    let at = Duration::from_millis;
    assert_eq!(wait.next(at(0)), WaitStep::Tick(at(2000)));
    assert_eq!(wait.next(at(900)), WaitStep::Look);
    assert_eq!(wait.next(at(1100)), WaitStep::Tick(at(900)));
    assert_eq!(wait.next(at(2000)), WaitStep::TakeBack);
    wait.taken_back(at(2100));
    assert_eq!(wait.next(at(4100)), WaitStep::Look);
    assert_eq!(wait.next(at(4101)), WaitStep::End);
}

#[test]
fn a_wait_without_an_end_only_looks() {
    let mut wait = KeyWait::new(None);
    assert_eq!(wait.next(Duration::ZERO), WaitStep::Look);
    assert_eq!(wait.next(Duration::from_mins(150)), WaitStep::Look);
}

#[test]
fn plymouth_is_told_which_keys() {
    assert_eq!(
        KeyWait::keys_arg(Some("123")).as_deref(),
        Some("--keys=123")
    );
    assert_eq!(KeyWait::keys_arg(None), None);
}
