use super::*;

#[test]
fn devices_get_a_readable_name() {
    assert_eq!(
        device_name("Mozilla/5.0 (Linux) mirall/3.16.0 (nixos)"),
        "Desktop sync client on Linux"
    );
    assert_eq!(
        device_name("Mozilla/5.0 (Windows) mirall/3.16.0"),
        "Desktop sync client on Windows"
    );
    assert_eq!(
        device_name("Mozilla/5.0 (Android) SyncApp/3.30.0"),
        "Android sync client"
    );
    assert_eq!(
        device_name("Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X)"),
        "iOS sync client"
    );
    assert_eq!(device_name(""), "A device");
    assert_eq!(device_name("curl/8.0"), "curl/8.0");
}

#[test]
fn ocs_xml_turns_lists_into_elements() {
    let mut out = String::new();
    to_xml(
        "data",
        &json!({"a": [1, 2], "b": true, "c": "x<y"}),
        &mut out,
    );
    assert_eq!(
        out,
        "<data><a><element>1</element><element>2</element></a><b>1</b><c>x&lt;y</c></data>"
    );
}
