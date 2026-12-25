use super::*;

#[test]
fn devices_get_a_readable_name() {
    let name = Client::device_name;
    assert_eq!(
        name("Mozilla/5.0 (Linux) mirall/3.16.0 (nixos)"),
        "Desktop sync client on Linux"
    );
    assert_eq!(
        name("Mozilla/5.0 (Windows) mirall/3.16.0"),
        "Desktop sync client on Windows"
    );
    assert_eq!(
        name("Mozilla/5.0 (Android) SyncApp/3.30.0"),
        "Android sync client"
    );
    assert_eq!(
        name("Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X)"),
        "iOS sync client"
    );
    assert_eq!(name("mirall/3"), "Desktop sync client");
    assert_eq!(name(""), "A device");
    assert_eq!(name("curl/8.0"), "curl/8.0");
}

#[test]
fn an_origin_is_never_made_of_odd_headers() {
    assert_eq!(
        Client::origin(Some("http"), Some("box.local:8080")),
        "http://box.local:8080"
    );
    assert_eq!(Client::origin(None, Some("[::1]")), "https://[::1]");
    assert_eq!(
        Client::origin(Some("ftp"), Some("a/b")),
        "https://localhost"
    );
    assert_eq!(Client::origin(None, None), "https://localhost");
}
