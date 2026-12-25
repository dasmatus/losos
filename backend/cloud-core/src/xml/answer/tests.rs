use super::*;

#[test]
fn multistatus_writes_found_and_missing() {
    let mut response = Response::new("/remote.php/dav/files/a/x y".into());
    response.put(Namespace::Dav.name("getetag"), Some("&quot;1&quot;".into()));
    response.put(Name::new("urn:x", "odd"), None);
    let out = Response::multistatus(&[response]);
    assert!(out.contains("<d:href>/remote.php/dav/files/a/x y</d:href>"));
    assert!(out.contains("<d:getetag>&quot;1&quot;</d:getetag>"));
    assert!(out.contains(r#"<x:odd xmlns:x="urn:x"/>"#));
    assert!(out.contains("404 Not Found"));
}

#[test]
fn a_plain_status_stands_alone() {
    let mut out = String::new();
    Response::gone("/a&b".into()).write(&mut out);
    assert_eq!(
        out,
        "<d:response><d:href>/a&amp;b</d:href><d:status>HTTP/1.1 404 Not Found</d:status></d:response>"
    );
}
