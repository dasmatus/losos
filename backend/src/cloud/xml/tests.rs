use super::*;

#[test]
fn a_propfind_names_its_properties_with_namespaces() {
    let body = r#"<?xml version="1.0"?>
<d:propfind xmlns:d="DAV:" xmlns:oc="http://owncloud.org/ns">
  <d:prop><d:getetag/><oc:fileid/><x:odd xmlns:x="urn:x"/></d:prop>
</d:propfind>"#;
    let req = parse_propfind(body).unwrap();
    assert_eq!(
        req,
        PropRequest::Props(vec![
            Name::new(DAV, "getetag"),
            Name::new(OC, "fileid"),
            Name::new("urn:x", "odd"),
        ])
    );
    assert_eq!(parse_propfind("").unwrap(), PropRequest::AllProp(vec![]));
    let names = r#"<propfind xmlns="DAV:"><propname/></propfind>"#;
    assert_eq!(parse_propfind(names).unwrap(), PropRequest::PropName);
}

#[test]
fn a_proppatch_keeps_values_and_order() {
    let body = r#"<d:propertyupdate xmlns:d="DAV:" xmlns:oc="http://owncloud.org/ns">
  <d:set><d:prop><oc:favorite>1</oc:favorite></d:prop></d:set>
  <d:remove><d:prop><oc:tags/></d:prop></d:remove>
</d:propertyupdate>"#;
    let changes = parse_proppatch(body).unwrap();
    match &changes[0] {
        PropChange::Set(e) => {
            assert!(e.is(OC, "favorite"));
            assert_eq!(*e.text(), "1");
        }
        PropChange::Remove(_) => panic!(),
    }
    assert_eq!(changes[1], PropChange::Remove(Name::new(OC, "tags")));
}

#[test]
fn entities_resolve_and_doctypes_are_refused() {
    let e = parse(r#"<a xmlns="urn:a">x &amp; y &#233;&#x41;</a>"#).unwrap();
    assert_eq!(*e.text(), "x & y éA");
    assert!(parse(r#"<!DOCTYPE a [<!ENTITY x "y">]><a>&x;</a>"#).is_err());
    assert!(parse("<a><b></a>").is_err());
    assert!(parse("").is_err());
}

#[test]
fn inner_xml_is_kept_for_dead_properties() {
    let e = parse(r#"<a xmlns="urn:a"><b>1</b><c/></a>"#).unwrap();
    assert_eq!(*e.inner_xml(), "<b>1</b><c/>");
}

#[test]
fn multistatus_writes_found_and_missing() {
    let mut r = Response::new("/remote.php/dav/files/a/x y".into());
    r.found_mut()
        .push((Name::new(DAV, "getetag"), "&quot;1&quot;".into()));
    r.missing_mut().push(Name::new("urn:x", "odd"));
    let out = multistatus(&[r]);
    assert!(out.contains("<d:href>/remote.php/dav/files/a/x y</d:href>"));
    assert!(out.contains("<d:getetag>&quot;1&quot;</d:getetag>"));
    assert!(out.contains(r#"<x:odd xmlns:x="urn:x"/>"#));
    assert!(out.contains("404 Not Found"));
    assert!(parse(&out).is_ok(), "the answer is well-formed XML");
}
