use super::KeyForm;
use crate::key::SpareKey;

#[test]
fn a_sign_in_goes_on_to_this_page_alone() {
    let next = |to: &str| KeyForm::read([("next", to)]).next();
    let here = "/basic/settings/logs";
    assert_eq!(next(here), here);
    assert_eq!(
        next("/basic/settings/logs?unit=lososd"),
        "/basic/settings/logs?unit=lososd"
    );
    for elsewhere in [
        "",
        "https://evil.example/",
        "//evil.example/basic/settings/logs",
        "/basic/settings/logs2",
        "/basic/settings/logs/key",
        "/basic/settings/logs?a\r\nSet-Cookie: x",
    ] {
        assert_eq!(next(elsewhere), here, "{elsewhere}");
    }
}

#[test]
fn only_the_boxs_key_gets_a_cookie() {
    let kept = SpareKey::read("abc");
    let cookie = |key: &str, kept| KeyForm::read([("key", key)]).cookie(kept);
    assert_eq!(
        cookie(" abc ", kept.as_ref()).unwrap(),
        "losos_spare=abc; Path=/basic; Secure; HttpOnly; SameSite=Strict"
    );
    assert_eq!(cookie("abd", kept.as_ref()), None);
    assert_eq!(cookie("", kept.as_ref()), None);
    assert_eq!(cookie("abc", None), None);
}

#[test]
fn another_site_signs_nobody_in() {
    assert!(KeyForm::from_here("") && KeyForm::from_here("same-origin"));
    assert!(KeyForm::from_here("none"));
    assert!(!KeyForm::from_here("cross-site") && !KeyForm::from_here("same-site"));
}
