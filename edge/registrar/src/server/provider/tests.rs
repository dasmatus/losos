use super::*;

#[test]
fn the_language_follows_the_visitors_order() {
    let mut h = HeaderMap::new();
    assert_eq!(Lang::from_headers(&h), Lang::En);
    h.insert(
        header::ACCEPT_LANGUAGE,
        HeaderValue::from_static("fr-FR, de-AT;q=0.8, sk;q=0.5"),
    );
    assert_eq!(Lang::from_headers(&h), Lang::De);
    h.insert(
        header::ACCEPT_LANGUAGE,
        HeaderValue::from_static("sk-SK,sk;q=0.9,en;q=0.8"),
    );
    assert_eq!(Lang::from_headers(&h), Lang::Sk);
    h.insert(header::ACCEPT_LANGUAGE, HeaderValue::from_static("ja"));
    assert_eq!(Lang::from_headers(&h), Lang::En);
}

#[test]
fn nothing_is_published_before_the_first_pass() {
    let d = Discovery::default();
    assert_eq!(d.document(), None);
    d.set_tenants(Routes::default());
    assert_eq!(d.document().as_deref(), Some("{}"));
}

#[test]
fn the_page_names_a_plain_host_only() {
    let page = offline_page(Lang::En, Some("mattbox.losos.cfd"), "502");
    assert!(page.contains("<strong>mattbox.losos.cfd</strong>"));
    assert!(page.contains("502 · LosOS edge"));
    let page = offline_page(Lang::En, None, "504");
    assert!(page.contains("at this address"));
}
