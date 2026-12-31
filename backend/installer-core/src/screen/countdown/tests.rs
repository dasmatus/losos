use super::{Countdown, Row};
use alloc::vec;
use core::time::Duration;

#[test]
fn it_opens_on_ten_seconds_and_never_shows_zero() {
    assert_eq!(Countdown::length(), Duration::from_secs(10));
    assert_eq!(Countdown::seconds(Countdown::length()), 10);
    assert_eq!(Countdown::seconds(Duration::from_millis(9_950)), 10);
    assert_eq!(Countdown::seconds(Duration::from_millis(9_000)), 9);
    assert_eq!(Countdown::seconds(Duration::from_millis(1)), 1);
}

#[test]
fn it_names_every_disk_and_how_to_cancel() {
    let countdown = Countdown::new(vec!["/dev/sda".into(), "/dev/nvme0n1".into()]);
    let rows = countdown.rows(Duration::from_millis(2_100));
    assert_eq!(rows[0], Row::Head("LosOS installs in 3 s".into()));
    assert_eq!(
        rows[2],
        Row::Warn("This erases /dev/sda, /dev/nvme0n1".into())
    );
    assert_eq!(rows[4], Row::Strong("Press any key to cancel.".into()));
    assert_eq!(
        countdown.log_line("Enter"),
        "losos-install: erasing /dev/sda /dev/nvme0n1 in 10 s; press Enter to cancel"
    );
}

#[test]
fn a_cancelled_one_says_that_nothing_was_erased() {
    let rows = Countdown::cancelled();
    assert!(rows.contains(&Row::Plain("Nothing was erased.".into())));
    assert!(Countdown::cancelled_line().ends_with("nothing was erased"));
}
