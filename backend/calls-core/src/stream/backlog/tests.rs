use super::*;

#[test]
fn a_stream_is_given_up_only_past_the_limit() {
    let backlog = Backlog::default();
    assert!(backlog.take(Limits::backlog()));
    assert!(!backlog.take(1));
}

#[test]
fn what_ffmpeg_took_makes_room_again() {
    let backlog = Backlog::default();
    assert!(backlog.take(Limits::backlog()));
    backlog.wrote(Limits::chunk());
    assert!(backlog.take(Limits::chunk()));
    assert!(!backlog.take(1));
}
