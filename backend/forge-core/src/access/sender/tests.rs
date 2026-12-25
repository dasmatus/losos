use super::Sender;

struct Sent;

impl Sent {
    fn elsewhere(method: &str, fetch_site: Option<&str>, origin: Option<&str>) -> bool {
        Sender {
            method,
            fetch_site,
            origin,
            host: "box.local",
        }
        .is_another_site()
    }
}

#[test]
fn a_safe_method_changes_nothing() {
    for method in ["GET", "HEAD", "OPTIONS"] {
        let evil = Some("https://evil.example");
        assert!(!Sent::elsewhere(method, Some("cross-site"), evil));
    }
    assert!(Sent::elsewhere("DELETE", Some("cross-site"), None));
}

#[test]
fn what_the_browser_says_decides_alone() {
    let evil = Some("https://evil.example");
    let own = Some("https://box.local");
    for site in ["same-origin", "none"] {
        assert!(!Sent::elsewhere("POST", Some(site), evil), "{site}");
    }
    for site in ["cross-site", "same-site", "odd"] {
        assert!(Sent::elsewhere("POST", Some(site), own), "{site}");
    }
}

#[test]
fn an_old_browsers_origin_must_be_this_host() {
    let post = |origin| Sent::elsewhere("POST", None, origin);
    assert!(!post(None), "git sends neither");
    for own in ["https://box.local", "http://BOX.local/", "box.local"] {
        assert!(!post(Some(own)), "{own}");
    }
    for other in ["null", "https://evil.example", "https://box.local:8443"] {
        assert!(post(Some(other)), "{other}");
    }
}

#[test]
fn a_null_origin_is_refused_whatever_the_host() {
    let sender = Sender {
        method: "POST",
        fetch_site: None,
        origin: Some("null"),
        host: "null",
    };
    assert!(sender.is_another_site());
    assert_eq!(Sender::refusal().status, 403);
}
