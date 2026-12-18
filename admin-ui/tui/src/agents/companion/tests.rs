use super::*;

#[test]
fn the_link_with_the_code_in_it_comes_first() {
    let mut code: DeviceCode = serde_json::from_value(serde_json::json!({
            "device_code": "authelia_dc_x",
            "user_code": "RDQXQRJZ",
            "verification_uri": "https://box.local/auth/consent/openid/device-authorization",
            "verification_uri_complete": "https://box.local/auth/consent/openid/device-authorization?user_code=RDQXQRJZ",
            "interval": 10,
            "expires_in": 599,
        }))
        .unwrap();
    assert!(code.link().ends_with("?user_code=RDQXQRJZ"));
    code.verification_uri_complete = None;
    assert!(code.link().ends_with("/device-authorization"));
    let bare: DeviceCode = serde_json::from_value(serde_json::json!({
        "device_code": "d", "user_code": "u", "verification_uri": "https://b/x",
    }))
    .unwrap();
    assert_eq!((bare.interval, bare.expires_in), (5, 600));
}

#[test]
fn a_form_is_escaped() {
    assert_eq!(
        form(&[("scope", SCOPE), ("client_id", CLIENT_ID)]),
        "scope=openid+profile+offline_access&client_id=losos-companion"
    );
}
