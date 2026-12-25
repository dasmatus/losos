//! The box's hidden addresses, through the real daemon.

use super::*;

#[test]
fn the_hidden_addresses_are_served_by_their_plugin() {
    let onion = "abcdefghijklmnopqrstuvwxyz234567abcdefghijklmnopqrstuvwx.onion";
    let garlic = "abcdefghijklmnopqrstuvwxyz234567abcdefghijklmnopqrst.b32.i2p";
    let hidden = TempDir::new().unwrap();
    let d = Daemon::start_with(&[("LOSOS_HIDDEN_DIR", hidden.path().to_str().unwrap())]);
    // Neither network on: no files, no names.
    let none = json!({"box": {"tor": null, "i2p": null}, "edge": {"tor": null, "i2p": null}});
    let a = d.admin("GET", "/api/hidden", &Value::Null);
    assert_eq!(a.status, 200);
    assert_eq!(a.json(), none);

    // What losos-hidden-sync and the heartbeat wrote, with a name that is
    // not one dropped on the way.
    std::fs::write(
        hidden.path().join("addresses.json"),
        json!({"front": {"tor": onion, "i2p": null}}).to_string(),
    )
    .unwrap();
    std::fs::write(
        hidden.path().join("edge.json"),
        json!({"tor": "javascript:alert(1)", "i2p": garlic}).to_string(),
    )
    .unwrap();
    assert_eq!(
        d.admin("GET", "/api/hidden", &Value::Null).json(),
        json!({"box": {"tor": onion, "i2p": null}, "edge": {"tor": null, "i2p": garlic}})
    );

    // The Network page's: sections.json says network.
    assert_eq!(d.person("ada", "GET", "/api/hidden").status, 403);
    assert_eq!(d.person("root", "GET", "/api/hidden").status, 200);
}
