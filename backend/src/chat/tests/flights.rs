//! Tests of questions to LosOS Login asked at once.

use std::time::Duration;

use super::*;

/// A LosOS Login that takes its time and counts the questions.
struct Slow(std::sync::atomic::AtomicUsize);
impl LoginGate for Slow {
    fn ask(&self, _: &Asked) -> Result<Option<(String, Vec<String>)>, ChatError> {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(300));
        Ok(Some(("eva".into(), vec![])))
    }
}

#[test]
fn requests_at_once_share_one_question_and_none_is_kept() {
    let gate = Slow(std::sync::atomic::AtomicUsize::new(0));
    let flights = Flights::default();
    let mut cookie = asked();
    cookie.set_cookie(Some("authelia_session=a".into()));
    std::thread::scope(|s| {
        let answers: Vec<_> = (0..8)
            .map(|_| s.spawn(|| flights.ask(&gate, &cookie).unwrap()))
            .collect();
        for a in answers {
            assert_eq!(a.join().unwrap(), Some(("eva".into(), vec![])));
        }
    });
    assert_eq!(gate.0.load(std::sync::atomic::Ordering::SeqCst), 1);
    // The next request asks again: a sign-out in between counts.
    flights.ask(&gate, &cookie).unwrap();
    assert_eq!(gate.0.load(std::sync::atomic::Ordering::SeqCst), 2);
    // Another cookie is another question.
    let mut other = cookie.clone();
    other.set_cookie(Some("authelia_session=b".into()));
    flights.ask(&gate, &other).unwrap();
    assert_eq!(gate.0.load(std::sync::atomic::Ordering::SeqCst), 3);
}
