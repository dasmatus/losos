use super::*;

fn entry(name: &str, content_type: &str, mtime: i64, dir: bool) -> Entry {
    Entry::build()
        .id(mtime)
        .owner("alice".into())
        .path(format!("Photos/{name}"))
        .name(name.into())
        .dir(dir)
        .size(10)
        .mtime(mtime)
        .etag("e".into())
        .mime(content_type.into())
        .checksum(None)
        .favorite(false)
        .done()
}

fn media() -> &'static str {
    r#"<?xml version="1.0"?>
<d:searchrequest xmlns:d="DAV:" xmlns:oc="http://owncloud.org/ns" xmlns:nc="http://losos.cloud/ns">
 <d:basicsearch>
  <d:select><d:prop><d:displayname/><oc:fileid/></d:prop></d:select>
  <d:from><d:scope><d:href>/files/alice</d:href><d:depth>infinity</d:depth></d:scope></d:from>
  <d:where><d:and>
    <d:or>
      <d:like><d:prop><d:getcontenttype/></d:prop><d:literal>image/%</d:literal></d:like>
      <d:like><d:prop><d:getcontenttype/></d:prop><d:literal>video/%</d:literal></d:like>
    </d:or>
    <d:gt><d:prop><d:getlastmodified/></d:prop><d:literal>100</d:literal></d:gt>
  </d:and></d:where>
  <d:orderby><d:order><d:prop><d:getlastmodified/></d:prop><d:descending/></d:order></d:orderby>
  <d:limit><d:nresults>2</d:nresults></d:limit>
 </d:basicsearch>
</d:searchrequest>"#
}

#[test]
fn the_phone_apps_media_search() {
    let q = parse(media(), "alice").unwrap();
    assert_eq!(q.limit(), 2);
    let hits = run(
        &q,
        vec![
            entry("a.jpg", "image/jpeg", 300, false),
            entry("b.mp4", "video/mp4", 400, false),
            entry("old.jpg", "image/jpeg", 50, false),
            entry("c.txt", "text/plain", 500, false),
            entry("d.png", "image/png", 200, false),
        ],
    );
    let names: Vec<&str> = hits.iter().map(|e| e.name().as_str()).collect();
    assert_eq!(names, ["b.mp4", "a.jpg"]);
}

#[test]
fn another_persons_scope_is_refused() {
    assert!(parse(media(), "bob").is_err());
}
