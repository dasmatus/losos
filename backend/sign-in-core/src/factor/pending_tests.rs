//! Challenges taken once and in time, and the oldest gone when full.

use super::pending::{Pending, Purpose, Window};
use super::totp::Totp;
use core::cell::Cell;
use losos_people_core::random::{NoRandom, Random};

/// Different bytes each time.
#[derive(Default)]
struct Counter(Cell<u64>);

impl Random for Counter {
    fn fill(&self, bytes: &mut [u8]) -> Result<(), NoRandom> {
        self.0.set(self.0.get() + 1);
        for (to, from) in bytes.iter_mut().zip(self.0.get().to_le_bytes()) {
            *to = from;
        }
        Ok(())
    }
}

#[test]
fn challenges_are_taken_once_and_in_time() {
    let (random, mut pending) = (Counter::default(), Pending::default());
    let made = |pending: &mut Pending| {
        pending
            .challenge(&random, Purpose::SignIn, 100)
            .expect("made")
    };
    let challenge = made(&mut pending);
    assert_eq!(pending.take(&challenge, 101), Some(Purpose::SignIn));
    assert_eq!(pending.take(&challenge, 102), None);
    let late = made(&mut pending);
    assert_eq!(pending.take(&late, 100 + Window::Ceremony.value()), None);
}

#[test]
fn an_elevation_and_a_held_app_run_out() {
    let mut pending = Pending::default();
    pending.elevate("digest", 100);
    assert_eq!(pending.elevated_until("digest", 399), Some(400));
    assert_eq!(pending.elevated_until("digest", 400), None);
    let app = Totp::from_bytes(b"12345678901234567890".to_vec());
    pending.hold_app("eva", app.clone(), 100);
    assert_eq!(pending.held_app("eva", 699), Some(app));
    assert_eq!(pending.held_app("eva", 700), None);
    pending.drop_app("eva");
    assert_eq!(pending.held_app("eva", 101), None);
}

#[test]
fn a_full_list_drops_its_oldest() {
    let (random, mut pending) = (Counter::default(), Pending::default());
    let mut first = None;
    for at in 0..=Window::Entries.value() {
        let now = 1_000 + u64::from(at > 0);
        let made = pending
            .challenge(&random, Purpose::SignIn, now)
            .expect("made");
        first.get_or_insert(made);
    }
    let first = first.expect("one");
    assert_eq!(pending.take(&first, 1_001), None);
}
