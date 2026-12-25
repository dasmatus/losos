use alloc::format;

use super::*;

#[test]
fn a_nonce_is_admitted_once_until_it_is_forgotten() {
    let mut window = NonceWindow::default();
    assert_eq!(window.admit("a", 1000), Ok(()));
    assert_eq!(window.admit("A", 1599), Err(Refusal::Replayed));
    assert_eq!(window.admit("b", 1599), Ok(()));
    assert_eq!(window.admit("a", 1000 + Span::Replay.secs()), Ok(()));
}

#[test]
fn a_window_full_of_live_nonces_refuses_rather_than_forgets() {
    let mut window = NonceWindow::default();
    for index in 0..100_000 {
        // The window is swept on every call, so fill it without calling.
        window.seen.insert(format!("{index}"), 1000);
    }
    assert_eq!(window.admit("new", 1000), Err(Refusal::Replayed));
    assert_eq!(window.admit("new", 1600), Ok(()));
}
