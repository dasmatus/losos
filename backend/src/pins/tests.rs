use super::*;
use crate::fake::FakeLosos;

fn multistatus() -> &'static str {
    r#"<?xml version="1.0"?>
<d:multistatus xmlns:d="DAV:" xmlns:s="http://sabredav.org/ns" xmlns:oc="http://owncloud.org/ns">
 <d:response><d:href>/remote.php/dav/files/notshared/Documents/</d:href>
  <d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype><oc:fileid>10</oc:fileid><oc:size>300</oc:size></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>
 <d:response><d:href>/remote.php/dav/files/notshared/Documents/zeta.pdf</d:href>
  <d:propstat><d:prop><d:resourcetype/><oc:fileid>12</oc:fileid><oc:size>100</oc:size></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>
 <d:response><d:href>/remote.php/dav/files/notshared/Documents/Tax%20%26%20bills/</d:href>
  <d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype><oc:fileid>11</oc:fileid><oc:size>200</oc:size></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>
 <d:response><d:href>/remote.php/dav/files/notshared/Documents/alpha.md</d:href>
  <d:propstat><d:prop><d:resourcetype/><oc:fileid>13</oc:fileid></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat>
  <d:propstat><d:prop><oc:size/></d:prop><d:status>HTTP/1.1 404 Not Found</d:status></d:propstat></d:response>
</d:multistatus>"#
}

#[test]
fn a_folder_is_listed_as_the_owner_and_a_cloud_that_is_down_says_so() {
    let mut f = FakeLosos::new();
    f.cloud_answers_mut()
        .push_back((207, multistatus().as_bytes().to_vec()));
    let out = cmd_cloud_files(&mut f, "/Documents", None).unwrap();
    assert_eq!(out["available"], true);
    assert_eq!(out["entries"].as_array().unwrap().len(), 3);
    assert_eq!(*f.cloud_calls(), ["list notshared /Documents"]);

    // Nothing queued: the fake is not answering.
    assert_eq!(
        cmd_cloud_files(&mut f, "/", None).unwrap()["reason"],
        "notUp"
    );
    f.cloud_answers_mut().push_back((404, Vec::new()));
    assert!(cmd_cloud_files(&mut f, "/Gone", None).is_err());
    assert!(cmd_cloud_files(&mut f, "/../x", None).is_err());
}

#[test]
fn a_search_asks_for_names_anywhere_and_reads_like_a_folder() {
    let mut f = FakeLosos::new();
    f.cloud_answers_mut()
        .push_back((207, multistatus().as_bytes().to_vec()));
    let out = cmd_cloud_files(&mut f, "/ignored", Some(" tax ")).unwrap();
    assert_eq!(out["query"], "tax");
    assert_eq!(out["path"], "/");
    assert_eq!(*f.cloud_calls(), ["search notshared tax"]);
    // Relative to the top, the folder the hits are in is part of them.
    assert_eq!(out["entries"][0]["path"], "/Documents");
    assert_eq!(out["entries"][1]["path"], "/Documents/Tax & bills");

    let long = "x".repeat(PinLimit::QueryChars.size() + 1);
    assert!(cmd_cloud_files(&mut f, "/", Some(&long)).is_err());
    assert!(cmd_cloud_files(&mut f, "/", Some("a\nb")).is_err());
}

#[test]
fn repositories_come_from_the_owners_account_on_losos_repos() {
    let mut f = FakeLosos::new();
    assert_eq!(cmd_git_repos(&mut f, None).unwrap()["reason"], "noGit");
    let mut f = FakeLosos::new().with_config_repo();
    assert_eq!(cmd_git_repos(&mut f, None).unwrap()["reason"], "notUp");
    f.git_routes_mut().insert(
        "accountRepos notshared".to_string(),
        (
            200,
            r#"[{"name":"site","owner":{"login":"notshared"},"private":false,"description":"web"},
                   {"name":"losos-config","owner":{"login":"notshared"},"private":true}]"#
                .to_string(),
        ),
    );
    let out = cmd_git_repos(&mut f, None).unwrap();
    assert_eq!(out["available"], true);
    assert_eq!(out["repos"][0]["name"], "losos-config");
    assert_eq!(out["repos"][0]["private"], true);
    assert_eq!(out["repos"][1]["description"], "web");
    let found = cmd_git_repos(&mut f, Some("WEB")).unwrap();
    assert_eq!(found["repos"].as_array().unwrap().len(), 1);
    assert_eq!(found["repos"][0]["name"], "site");
}
