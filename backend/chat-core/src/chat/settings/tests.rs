use super::{json, Settings};

#[test]
fn what_is_missing_has_its_default() {
    let settings = Settings::from_values("127.0.0.1:8008", " box.local\n", None, None);
    assert_eq!(settings.server_name, "box.local");
    assert_eq!(settings.login, "127.0.0.1:9091");
    assert!(!settings.federation);
    assert!(Settings::is_loopback(&settings.homeserver));
    assert!(!Settings::is_loopback("192.168.1.2:8008"));
    assert_eq!(
        settings.view(false),
        json!({ "available": false, "reason": "starting",
                "serverName": "box.local", "federation": false })
    );
}
