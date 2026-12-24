//! The templates: unique slugs, ids that read back, and how one is copied.

use losos_store_core::templates::{DavWrite, Placing, Template};

#[test]
fn every_template_has_a_unique_slug_and_reads_back_from_its_id() {
    let mut slugs: Vec<&str> = Template::all().iter().map(|t| t.entry().slug).collect();
    slugs.sort_unstable();
    slugs.dedup();
    assert_eq!(slugs.len(), Template::all().len());
    for t in Template::all() {
        assert_eq!(Template::from_id(&t.item().id), Some(t));
    }
    assert_eq!(Template::from_id("template:losos:nope"), None);
}

fn target(user: &str, path: &str) -> String {
    let user = user.split_whitespace().next().unwrap_or("");
    format!("/files/{user}{path}/")
}

#[test]
fn a_put_never_replaces_and_names_the_person() {
    let bytes = DavWrite::NewFile {
        user: "notshared",
        path: "/Templates/Germany/a b.tmplt",
        body: "x",
    }
    .request(target, "LosOS admin page");
    assert!(
        bytes.starts_with("PUT /files/notshared/Templates/Germany/a b.tmplt HTTP/1.1\r\n"),
        "{bytes}"
    );
    assert!(bytes.contains("If-None-Match: *\r\n"));
    assert!(bytes.contains("X-Losos-Cloud-User: notshared\r\n"));
    assert!(bytes.ends_with("\r\n\r\nx"));
    let mkcol = DavWrite::Folder {
        user: "eve\r\nX: y",
        path: "/Templates",
    }
    .request(target, "LosOS admin page");
    assert!(
        mkcol.starts_with("MKCOL /files/eve/Templates/ HTTP/1.1\r\n"),
        "{mkcol}"
    );
    assert!(mkcol.contains("X-Losos-Cloud-User: eveX: y\r\n"));
}

#[test]
fn a_copy_makes_its_folders_first_and_keeps_one_already_there() {
    let placing = Placing::of(Template::Din5008FormB);
    assert_eq!(placing.folders, ["/Templates", "/Templates/Germany"]);
    assert!(Placing::folder_made("/Templates", 405).is_ok());
    assert_eq!(
        Placing::folder_made("/Templates", 507)
            .unwrap_err()
            .to_string(),
        "LosOS Cloud did not make the folder /Templates: 507"
    );
    assert!(!placing.clone().landed(201).unwrap().kept_existing);
    assert!(placing.clone().landed(412).unwrap().kept_existing);
    assert_eq!(
        placing.landed(507).unwrap_err().to_string(),
        "LosOS Cloud did not take the template: 507"
    );
}
