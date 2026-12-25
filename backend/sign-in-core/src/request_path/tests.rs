use super::RequestPath;

#[test]
fn reads_the_path_as_nginx_routes_it() {
    for (raw, normal) in [
        ("/cloud/api/x", "/cloud/api/x"),
        ("//cloud/api/", "/cloud/api"),
        ("/./cloud/", "/cloud"),
        ("/settings/../repos/api", "/repos/api"),
        ("/%63loud/api", "/cloud/api"),
        ("/x%2F..%2Frepos/", "/repos"),
        ("/../../cloud", "/cloud"),
        ("/repos?x=/../y", "/repos"),
        ("/%zz/%4", "/%zz/%4"),
        ("", "/"),
    ] {
        assert_eq!(RequestPath::of(raw), RequestPath(normal.into()), "{raw}");
    }
}

#[test]
fn names_the_first_segment() {
    assert_eq!(RequestPath::of("//wiki//a/b").first_segment(), "wiki");
    assert_eq!(RequestPath::of("/?x").first_segment(), "");
    assert_eq!(RequestPath::of("/kb").first_segment(), "kb");
}
