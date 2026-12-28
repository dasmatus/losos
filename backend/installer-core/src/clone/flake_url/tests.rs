use super::FlakeUrl;

#[test]
fn flake_host_covers_the_url_spellings() {
    let host = |url| FlakeUrl(url).host();
    assert_eq!(
        host("https://github.com/dasmatus/losos.git").as_deref(),
        Some("github.com")
    );
    assert_eq!(
        host("git+https://github.com/dasmatus/losos").as_deref(),
        Some("github.com")
    );
    assert_eq!(
        host("https://example.org:8443/x.git").as_deref(),
        Some("example.org")
    );
    assert_eq!(
        host("ssh://git@example.org:2222/x.git").as_deref(),
        Some("example.org")
    );
    assert_eq!(
        host("git@github.com:dasmatus/losos.git").as_deref(),
        Some("github.com")
    );
    assert_eq!(
        host("https://user:pw@example.org/x").as_deref(),
        Some("example.org")
    );
    assert_eq!(host("file:///srv/losos"), None);
    assert_eq!(host("/srv/losos"), None);
    assert_eq!(host("./losos"), None);
}
