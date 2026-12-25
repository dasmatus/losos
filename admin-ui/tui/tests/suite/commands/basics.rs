//! Version, options and keys, with no box.

use crate::common::Client;

#[test]
fn prints_its_version_and_its_commands() {
    let client = Client::new();
    let r = client.run(&["--version"], "");
    assert_eq!(r.code(), 0);
    assert!(r.out().starts_with("losos "), "{}", r.out());
    let r = client.run(&["--help"], "");
    assert_eq!(r.code(), 0);
    for command in ["login", "logout", "hosts", "key", "call", "edge", "ci"] {
        assert!(
            r.out().contains(&format!("  {command} ")),
            "{command} missing from {}",
            r.out()
        );
    }
    let r = client.run(&["--help", "--lang", "sk"], "");
    assert!(r.out().contains("Príkazy"), "{}", r.out());
    let r = client.run(&["call"], "");
    assert_eq!(r.code(), 2, "a usage error");
    assert!(r.err().contains("<METHOD>"), "{}", r.err());
}

#[test]
fn takes_global_options_before_the_command_and_refuses_a_url_there() {
    let client = Client::new();
    let r = client.run(&["--lang", "sk", "-v", "hosts"], "");
    assert_eq!(r.code(), 0, "{}", *r.err());
    let r = client.run(&["--theme", "light", "key", "list"], "");
    assert_eq!(r.code(), 0, "{}", *r.err());
    let r = client.run(&["--lang", "en", "call", "GET"], "");
    assert_eq!(r.code(), 2, "a usage error");
    assert!(r.err().contains("<PATH>"), "{}", r.err());
    let r = client.run(&["mattbox.local", "hosts"], "");
    assert_eq!(r.code(), 2, "a usage error");
    assert!(r.err().contains("--host mattbox.local"), "{}", r.err());
}
