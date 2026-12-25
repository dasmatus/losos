//! The companion signed in with the terminal's own sign-in: nobody is asked
//! again, and an older box still asks.

use losos::agents::companion;

use super::desk;

#[test]
fn a_signed_in_terminal_is_not_asked_again_for_the_ai_tools() {
    let d = desk(&[]);
    let signed_in = d.client.run(&["auth", "login", d.host.url()], "");
    assert_eq!(
        signed_in.code(),
        0,
        "{}{}",
        *signed_in.out(),
        *signed_in.err()
    );
    d.host.login().lock().unwrap().set_exchanges(true);
    let r = d.client.run(&["agents", "install", "zed", "--yes"], "");
    assert_eq!(r.code(), 0, "{}{}", *r.out(), *r.err());
    assert!(!format!("{}{}", r.out(), r.err()).contains("WDJBMJHT"));
    assert_eq!(
        d.host.login().lock().unwrap().polls(),
        0,
        "no code was shown"
    );
    let kept = companion::get(d.keychain.as_ref(), d.host.url()).unwrap();
    assert_ne!(*kept.unwrap().refresh_token(), "");
}

#[test]
fn an_older_box_still_asks() {
    let d = desk(&[]);
    assert_eq!(d.client.run(&["auth", "login", d.host.url()], "").code(), 0);
    let r = d.client.run(&["agents", "install", "zed", "--yes"], "");
    assert_eq!(r.code(), 0, "{}{}", *r.out(), *r.err());
    assert!(format!("{}{}", r.out(), r.err()).contains("WDJB"));
    assert!(d.host.login().lock().unwrap().polls() > 0);
}
