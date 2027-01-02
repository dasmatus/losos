use super::Again;
use crate::forge::importing::under_way::UnderWay;
use crate::forge::importing::Stop;
use losos_forge_core::import::Trouble;
use std::cell::Cell;
use std::time::Duration;

/// What `trouble` comes to when the site answers from the `works`th try on,
/// and how often it was asked.
fn asked(trouble: Trouble, works: usize) -> (Result<usize, Stop>, usize) {
    let going = UnderWay::default().begin(1);
    let times = Cell::new(0);
    let answer = Again::new(&going, Duration::from_micros(10)).ask(|| {
        times.set(times.get() + 1);
        if times.get() < works {
            return Err(trouble);
        }
        Ok(times.get())
    });
    (answer, times.get())
}

#[test]
fn a_question_is_asked_until_it_is_answered() {
    assert!(matches!(asked(Trouble::Network, 4), (Ok(4), 4)));
}

#[test]
fn it_stops_after_four_tries() {
    let (answer, times) = asked(Trouble::Network, 9);
    assert!(matches!(answer, Err(Stop::Said(Trouble::Network))));
    assert_eq!(times, 4);
}

#[test]
fn a_refusal_is_not_asked_again() {
    let (answer, times) = asked(Trouble::Limit, 2);
    assert!(matches!(answer, Err(Stop::Said(Trouble::Limit))));
    assert_eq!(times, 1);
}

#[test]
fn nobody_waits_for_a_deleted_repository() {
    let under_way = UnderWay::default();
    let going = under_way.begin(1);
    under_way.call_off(1);
    let again = Again::new(&going, Duration::from_hours(1));
    let answer: Result<(), Stop> = again.ask(|| Err(Trouble::Network));
    assert!(matches!(answer, Err(Stop::CalledOff)));
}
