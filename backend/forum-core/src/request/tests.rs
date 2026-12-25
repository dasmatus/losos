use super::*;

#[test]
fn a_sign_in_name_starts_with_a_letter() {
    for good in ["eva", "e", "eva.n-o_1"] {
        assert!(SignInName::is_ok(good), "{good}");
    }
    for bad in ["", "Eva", "1eva", ".eva", "eva/x", "č", &"e".repeat(65)] {
        assert!(!SignInName::is_ok(bad), "{bad}");
    }
}

#[test]
fn a_query_gives_its_first_value() {
    assert_eq!(Query::value("a=1&a=2", "a").as_deref(), Some("1"));
    assert_eq!(Query::value("a=%C4%8D", "a").as_deref(), Some("č"));
    assert_eq!(Query::value("b=1", "a"), None);
    assert_eq!(Query::page("page=3"), 3);
    assert_eq!(Query::page("page=-1"), 0);
    assert_eq!(Query::page("page=99999999"), 10_000);
    assert_eq!(Query::after("after=12"), Some(12));
    assert_eq!(Query::after("after=x"), None);
    assert_eq!(Query::target("/blog/eva/inbox", ""), "/blog/eva/inbox");
    assert_eq!(Query::target("/inbox", "a=1&b"), "/inbox?a=1&b");
}

#[test]
fn another_sites_form_is_told_from_our_own() {
    let host = "box.local";
    assert!(!Origins::cross_site("", "", host));
    assert!(!Origins::cross_site(
        "same-origin",
        "http://BOX.local",
        host
    ));
    assert!(!Origins::cross_site(
        "",
        "http://box.local:81",
        "box.local:81"
    ));
    assert!(Origins::cross_site("cross-site", "", host));
    assert!(Origins::cross_site("same-site", "http://box.local", host));
    for origin in ["null", "https://evil.example", "http://box.local:81", "x"] {
        assert!(Origins::cross_site("", origin, host), "{origin}");
    }
}

#[test]
fn a_box_is_named_by_its_local_name_only() {
    assert_eq!(Origins::box_name("salmon.local:80"), Some("salmon"));
    for host in [".local", "192.168.1.4", "box.example", ""] {
        assert_eq!(Origins::box_name(host), None, "{host}");
    }
    assert_eq!(Origins::reached("https", "box.local"), "https://box.local");
    assert_eq!(Origins::reached("ftp", "box.local"), "http://box.local");
}
