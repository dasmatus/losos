//! Whose turn it is, and when nobody's is.

use losos_states::State;

use crate::{Attempt, Book, Kind, Model, Pause, Rests};

#[test]
fn a_model_at_its_limit_makes_way_until_its_time() {
    let mut rests = Rests::default();
    assert_eq!(rests.next(100), Some(Model::DeepSeekFlash));
    rests.limited(Model::DeepSeekFlash, 100, Some(7200));
    assert_eq!(rests.next(100), Some(Model::HyFlash));
    assert_eq!(rests.until(Model::DeepSeekFlash, 100), Some(7300));
    assert_eq!(rests.next(7300), Some(Model::DeepSeekFlash));
}

#[test]
fn when_all_rest_the_box_waits_for_the_first() {
    let mut book = Book::default();
    for (at, model) in Model::all().into_iter().enumerate() {
        assert_eq!(book.paused(100), None);
        book.rests_mut().limited(model, 100, Some(9000 - at as u64));
    }
    assert_eq!(book.rests().next(100), None);
    assert_eq!(book.paused(100), Some(Pause::Models(9095)));
    assert_eq!(book.paused(9095), None);
}

#[test]
fn a_named_time_is_believed_within_reason() {
    let mut rests = Rests::default();
    rests.limited(Model::BigPickle, 0, None);
    assert_eq!(rests.until(Model::BigPickle, 0), Some(3600));
    rests.limited(Model::BigPickle, 0, Some(u64::MAX));
    assert_eq!(rests.until(Model::BigPickle, 0), Some(604_800));
}

fn attempt(id: &str, at: u64, model: &str) -> Attempt {
    let mut attempt = Attempt::new(Kind::App, id, id, at, false);
    attempt.set_model(model.into());
    attempt.end(State::Failed, "noHelp", None);
    attempt
}

#[test]
fn a_service_gets_three_attempts_a_day() {
    let mut book = Book::default();
    book.begin(attempt("wiki", 5, ""));
    for at in [10, 20, 30] {
        assert_eq!(book.paused_for(Kind::App, "wiki", at), None);
        book.begin(attempt("wiki", at, "big-pickle"));
    }
    assert_eq!(
        book.paused_for(Kind::App, "wiki", 40),
        Some(Pause::Service(86_410))
    );
    assert_eq!(book.paused_for(Kind::App, "other", 40), None);
    assert_eq!(book.paused_for(Kind::Store, "wiki", 40), None);
    assert_eq!(book.paused_for(Kind::App, "wiki", 86_410), None);
}

#[test]
fn the_box_asks_twenty_times_a_day() {
    let mut book = Book::default();
    for at in 0..20 {
        assert_eq!(book.paused(at), None);
        book.asked(at);
    }
    assert_eq!(
        (book.asks_left(20), book.paused(20)),
        (0, Some(Pause::Box(86_400)))
    );
    assert_eq!(book.asks_left(86_401), 2);
}

#[test]
fn the_file_reads_back_and_stays_short() {
    let mut book = Book::default();
    for at in 0..150 {
        book.begin(attempt("wiki", at, "big-pickle"));
    }
    book.rests_mut().silent(Model::Flint, 1);
    let text = serde_json::to_string(&book).unwrap();
    let read: Book = serde_json::from_str(&text).unwrap();
    assert_eq!((read.attempts().len(), &read), (100, &book));
    assert_eq!(read.last(Kind::App, "wiki").unwrap().at(), 149);
    assert_eq!(serde_json::from_str::<Book>("{}").unwrap(), Book::default());
}
