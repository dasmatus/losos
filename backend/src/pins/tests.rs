use super::*;
use crate::fake::FakeLosos;

#[test]
fn a_listing_is_one_propfind_as_the_owner() {
    let bytes = request_bytes(&CloudRequest::List {
        user: "notshared",
        path: "/My Files/ü",
    });
    let text = String::from_utf8(bytes).unwrap();
    assert!(text
        .starts_with("PROPFIND /remote.php/dav/files/notshared/My%20Files/%C3%BC/ HTTP/1.1\r\n"));
    assert!(text.contains("X-Losos-Cloud-User: notshared\r\n"));
    assert!(!text.contains("Authorization"));
    assert!(text.contains("Depth: 1\r\n"));
    assert!(text.ends_with("</d:propfind>"));
    let len = PROPFIND_BODY.len();
    assert!(text.contains(&format!("Content-Length: {len}\r\n")));
}

#[test]
fn minting_names_the_app_password_after_the_computer() {
    let text = String::from_utf8(request_bytes(&CloudRequest::MintKey {
        user: "notshared",
        device: "LosOS terminal on laptop\r\nX-Evil: 1",
    }))
    .unwrap();
    assert!(text.starts_with("GET /ocs/v2.php/core/getapppassword HTTP/1.1\r\n"));
    assert!(text.contains("OCS-APIRequest: true\r\n"));
    assert!(text.contains("User-Agent: LosOS terminal on laptopX-Evil: 1\r\n"));
    assert!(!text.contains("\r\nX-Evil"));
}

#[test]
fn chunked_and_plain_bodies_both_read() {
    let plain = b"HTTP/1.1 207 Multi-Status\r\nContent-Length: 2\r\n\r\nok";
    assert_eq!(split_response(plain), Some((207, b"ok".to_vec())));
    let chunked =
            b"HTTP/1.1 207 Multi-Status\r\nTransfer-Encoding: chunked\r\n\r\n4\r\nWiki\r\n5;x=y\r\npedia\r\n0\r\n\r\n";
    assert_eq!(split_response(chunked), Some((207, b"Wikipedia".to_vec())));
    assert_eq!(split_response(b"garbage"), None);
}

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
fn a_folder_reads_as_its_entries_folders_first() {
    let rows = parse_multistatus(multistatus(), "notshared", "/Documents");
    let names: Vec<&str> = rows.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["Tax & bills", "alpha.md", "zeta.pdf"]);
    assert_eq!(rows[0].path, "/Documents/Tax & bills");
    assert!(rows[0].folder);
    assert_eq!(rows[0].id, 11);
    assert_eq!(rows[1].size, None);
    assert_eq!(rows[2].size, Some(100));
}

#[test]
fn a_folder_is_listed_as_the_owner_and_a_cloud_that_is_down_says_so() {
    let mut f = FakeLosos::new();
    f.cloud_answers
        .push_back((207, multistatus().as_bytes().to_vec()));
    let out = cmd_cloud_files(&mut f, "/Documents", None).unwrap();
    assert_eq!(out["available"], true);
    assert_eq!(out["entries"].as_array().unwrap().len(), 3);
    assert_eq!(f.cloud_calls, ["list notshared /Documents"]);

    // Nothing queued: the fake is not answering.
    assert_eq!(
        cmd_cloud_files(&mut f, "/", None).unwrap()["reason"],
        "notUp"
    );
    f.cloud_answers.push_back((404, Vec::new()));
    assert!(cmd_cloud_files(&mut f, "/Gone", None).is_err());
    assert!(cmd_cloud_files(&mut f, "/../x", None).is_err());
}

#[test]
fn a_search_asks_for_names_anywhere_and_reads_like_a_folder() {
    let mut f = FakeLosos::new();
    f.cloud_answers
        .push_back((207, multistatus().as_bytes().to_vec()));
    let out = cmd_cloud_files(&mut f, "/ignored", Some(" tax ")).unwrap();
    assert_eq!(out["query"], "tax");
    assert_eq!(out["path"], "/");
    assert_eq!(f.cloud_calls, ["search notshared tax"]);
    // Relative to the top, the folder the hits are in is part of them.
    assert_eq!(out["entries"][0]["path"], "/Documents");
    assert_eq!(out["entries"][1]["path"], "/Documents/Tax & bills");

    let long = "x".repeat(MAX_QUERY_CHARS + 1);
    assert!(cmd_cloud_files(&mut f, "/", Some(&long)).is_err());
    assert!(cmd_cloud_files(&mut f, "/", Some("a\nb")).is_err());
}

#[test]
fn the_search_body_escapes_the_text_and_drops_wildcards() {
    let text = String::from_utf8(request_bytes(&CloudRequest::Search {
        user: "notshared",
        query: "a<b>%&",
    }))
    .unwrap();
    assert!(text.starts_with("SEARCH /remote.php/dav/ HTTP/1.1\r\n"));
    assert!(text.contains("<d:literal>%a&lt;b&gt;&amp;%</d:literal>"));
    assert!(text.contains("<d:href>/files/notshared</d:href>"));
    let body = text.split("\r\n\r\n").nth(1).unwrap();
    assert!(text.contains(&format!("Content-Length: {}\r\n", body.len())));
}

#[test]
fn repositories_come_from_the_owners_account_on_losos_repos() {
    let mut f = FakeLosos::new();
    assert_eq!(cmd_git_repos(&mut f, None).unwrap()["reason"], "noGit");
    let mut f = FakeLosos::new().with_config_repo();
    assert_eq!(cmd_git_repos(&mut f, None).unwrap()["reason"], "notUp");
    f.git_routes.insert(
        "GET /api/v1/users/notshared/repos".to_string(),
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
