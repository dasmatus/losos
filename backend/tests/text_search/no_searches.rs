//! A box without the searches says so, without a 404.

use super::*;

#[test]
fn a_box_without_the_searches_says_so_without_a_404() {
    let dir = TempDir::new().unwrap();
    let d = dir.path();
    // The cloud socket is configured but nothing listens yet; Git is off.
    let daemon = Daemon::start(d, &[("LOSOS_SEARCH_CLOUD_SOCKET", d.join("absent.sock"))]);
    let (status, body) = daemon.ask("/api/cloud/text?q=tax");
    assert_eq!((status, body["available"].clone()), (200, false.into()));
    assert_eq!(body["reason"], "notUp");
    let (status, body) = daemon.ask("/api/repos/text?q=tax");
    assert_eq!((status, body["available"].clone()), (200, false.into()));
    assert_eq!(body["reason"], "noGit");
}
