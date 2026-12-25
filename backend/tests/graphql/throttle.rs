//! Wrong tokens at `/api/graphql` slow their address down as anywhere else.

use super::daemon::Daemon;

#[test]
fn guesses_are_counted_and_a_right_one_shows_nothing_while_held_back() {
    let daemon = Daemon::plain();
    let from = ("X-Real-IP", "192.168.1.66");
    // Ten are free; the eleventh and later ones hold the address back.
    for guess in 0..13 {
        let token = format!("Bearer {guess:064}");
        let reply = daemon.ask(&[from, ("Authorization", &token)], "{ __typename }");
        assert_eq!(
            reply.status(),
            if guess < 11 { 401 } else { 429 },
            "{guess}"
        );
    }
    let spare = daemon.spare();
    let held = daemon.ask(&[from, ("Authorization", &spare)], "{ __typename }");
    assert_eq!(held.status(), 429, "{held:?}");
    assert!(held.head().contains("retry-after:"), "{}", held.head());
    let route = daemon.send("GET", "/api/me", &[from, ("Authorization", &spare)], "");
    assert_eq!((route.status(), route.body()), (429, held.body()));
    // Another address goes on, and so do its fields.
    let other = [("X-Real-IP", "192.168.1.67"), ("Authorization", &*spare)];
    let reply = daemon.ask(&other, "{ whoami { spareKey } }");
    assert_eq!(
        reply.body()["data"]["whoami"]["spareKey"],
        true,
        "{reply:?}"
    );
}
