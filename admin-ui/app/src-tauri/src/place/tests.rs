use super::*;

#[test]
fn a_box_has_its_own_pages_alone() {
    let own = Place {
        url: "https://a.local:8443".into(),
        pin: None,
    };
    let page = |url: &str| url.parse::<tauri::Url>().unwrap();
    let here = page("https://a.local:8443/cloud/");
    assert!(own.has(&here));
    for url in [
        "https://b.local:8443/",
        "https://a.local/",
        "http://a.local:8443/",
    ] {
        let other = page(url);
        assert!(!own.has(&other), "{url}");
        assert!(!own.has_all([here.clone(), other].into_iter()), "{url}");
    }
    assert!(own.has_all([here].into_iter()));
    assert!(!own.has_all(std::iter::empty()));
}
