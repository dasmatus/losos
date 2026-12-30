//! Which claims come from the box's own page.

use crate::origin::ClaimOrigin;

fn json_type() -> &'static str {
    "application/json"
}

#[test]
fn claim_from_the_box_own_page_passes() {
    assert_eq!(
        ClaimOrigin::claim_fault(
            Some(json_type()),
            Some("mattbox.local"),
            Some("http://mattbox.local"),
            "mattbox"
        ),
        None
    );
    assert_eq!(
        ClaimOrigin::claim_fault(
            Some("application/json; charset=utf-8"),
            Some("MattBox.local:443"),
            Some("https://mattbox.local"),
            "mattbox"
        ),
        None
    );
    assert_eq!(
        ClaimOrigin::claim_fault(
            Some(json_type()),
            Some("192.168.1.20"),
            Some("http://192.168.1.20"),
            "mattbox"
        ),
        None
    );
    assert_eq!(
        ClaimOrigin::claim_fault(Some(json_type()), Some("[fe80::1]:80"), None, "mattbox"),
        None
    );
    // curl on the box, or a VM test talking to lososd directly.
    assert_eq!(
        ClaimOrigin::claim_fault(Some(json_type()), Some("127.0.0.1:8082"), None, "mattbox"),
        None
    );
    // A browser reaching this box through a port forward (a VM's
    // `localhost:8080`): the page's own host is `localhost`.
    assert_eq!(
        ClaimOrigin::claim_fault(
            Some(json_type()),
            Some("localhost:8080"),
            Some("http://localhost:8080"),
            "mattbox"
        ),
        None
    );
}

#[test]
fn claim_as_a_simple_request_is_refused() {
    // What a cross-site page sends to skip the CORS preflight.
    assert!(
        ClaimOrigin::claim_fault(Some("text/plain"), Some("mattbox.local"), None, "mattbox")
            .is_some()
    );
    assert!(ClaimOrigin::claim_fault(None, Some("mattbox.local"), None, "mattbox").is_some());
    assert!(ClaimOrigin::claim_fault(
        Some("application/x-www-form-urlencoded"),
        Some("mattbox.local"),
        None,
        "mattbox"
    )
    .is_some());
}

#[test]
fn claim_under_dns_rebinding_is_refused() {
    // Same-origin to the browser, but the Host is the attacker's name.
    assert!(ClaimOrigin::claim_fault(
        Some(json_type()),
        Some("evil.example:80"),
        Some("http://evil.example"),
        "mattbox"
    )
    .is_some());
    assert!(
        ClaimOrigin::claim_fault(Some(json_type()), Some("evil.example"), None, "mattbox")
            .is_some()
    );
    assert!(ClaimOrigin::claim_fault(
        Some(json_type()),
        Some("mattbox.evil.example"),
        None,
        "mattbox"
    )
    .is_some());
    assert!(ClaimOrigin::claim_fault(Some(json_type()), None, None, "mattbox").is_some());
    // An unreadable hostname leaves only IP literals.
    assert!(ClaimOrigin::claim_fault(Some(json_type()), Some(".local"), None, "").is_some());
}

#[test]
fn claim_from_another_origin_is_refused() {
    assert!(ClaimOrigin::claim_fault(
        Some(json_type()),
        Some("mattbox.local"),
        Some("https://evil.example"),
        "mattbox"
    )
    .is_some());
    assert!(ClaimOrigin::claim_fault(
        Some(json_type()),
        Some("mattbox.local"),
        Some("null"),
        "mattbox"
    )
    .is_some());
}
