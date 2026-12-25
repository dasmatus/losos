//! The bytes of each request.

use alloc::{format, string::String};

use crate::pins::bodies::Body;
use crate::pins::{CloudRequest, CloudWrite};

#[test]
fn a_listing_is_one_propfind_as_the_owner() {
    let bytes = CloudRequest::List {
        user: "notshared",
        path: "/My Files/ü",
    }
    .bytes();
    let text = String::from_utf8(bytes).unwrap();
    assert!(text
        .starts_with("PROPFIND /remote.php/dav/files/notshared/My%20Files/%C3%BC/ HTTP/1.1\r\n"));
    assert!(text.contains("X-Losos-Cloud-User: notshared\r\n"));
    assert!(!text.contains("Authorization"));
    assert!(text.contains("Depth: 1\r\n"));
    assert!(text.ends_with("</d:propfind>"));
    let len = Body::Folder.text().len();
    assert!(text.contains(&format!("Content-Length: {len}\r\n")));
}

#[test]
fn minting_names_the_app_password_after_the_computer() {
    let text = String::from_utf8(
        CloudRequest::MintKey {
            user: "notshared",
            device: "LosOS terminal on laptop\r\nX-Evil: 1",
        }
        .bytes(),
    )
    .unwrap();
    assert!(text.starts_with("GET /ocs/v2.php/core/getapppassword HTTP/1.1\r\n"));
    assert!(text.contains("OCS-APIRequest: true\r\n"));
    assert!(text.contains("User-Agent: LosOS terminal on laptopX-Evil: 1\r\n"));
    assert!(!text.contains("\r\nX-Evil"));
}

#[test]
fn the_search_body_escapes_the_text_and_drops_wildcards() {
    let text = String::from_utf8(
        CloudRequest::Search {
            user: "notshared",
            query: "a<b>%&",
        }
        .bytes(),
    )
    .unwrap();
    assert!(text.starts_with("SEARCH /remote.php/dav/ HTTP/1.1\r\n"));
    assert!(text.contains("<d:literal>%a&lt;b&gt;&amp;%</d:literal>"));
    assert!(text.contains("<d:href>/files/notshared</d:href>"));
    let body = text.split("\r\n\r\n").nth(1).unwrap();
    assert!(text.contains(&format!("Content-Length: {}\r\n", body.len())));
}

#[test]
fn a_contact_search_is_a_graphql_request() {
    let query = "Žofia \"&\" co+~*'";
    let text = String::from_utf8(
        CloudRequest::ContactMatches {
            user: "eva",
            query,
            want: "email",
        }
        .bytes(),
    )
    .unwrap();
    let (head, body) = text.split_once("\r\n\r\n").unwrap();
    assert!(head.starts_with(
        "POST /cloud/api/graphql HTTP/1.1\r\nHost: localhost\r\nX-Losos-Cloud-User: eva\r\n"
    ));
    assert!(head.contains("Content-Type: application/json; charset=utf-8\r\n"));
    assert!(head.contains(&format!("Content-Length: {}\r\n", body.len())));
    let asked: serde_json::Value = serde_json::from_str(body).unwrap();
    assert_eq!(asked["variables"]["q"], query);
    assert_eq!(asked["variables"]["want"], "email");
    assert!(asked["query"]
        .as_str()
        .unwrap()
        .contains("contactMatches(q: $q, want: $want)"));
}

#[test]
fn an_arrival_names_the_person_and_an_address_book_is_reported() {
    let arrive = CloudRequest::Arrive {
        user: "eva",
        display_name: "Eva\r\nK",
    };
    assert_eq!(
        String::from_utf8(arrive.bytes()).unwrap(),
        "GET /ocs/v2.php/cloud/user HTTP/1.1\r\nHost: localhost\r\n\
         X-Losos-Cloud-User: eva\r\nX-Losos-Cloud-Name: EvaK\r\nOCS-APIRequest: true\r\n\
         User-Agent: LosOS admin page\r\nConnection: close\r\n\r\n"
    );
    let cards = CloudRequest::Cards {
        user: "eva",
        href: "/remote.php/dav/x/",
    };
    let body = Body::Cards.text();
    assert_eq!(
        String::from_utf8(cards.bytes()).unwrap(),
        format!(
            "REPORT /remote.php/dav/x/ HTTP/1.1\r\nHost: localhost\r\n\
             X-Losos-Cloud-User: eva\r\nDepth: 1\r\n\
             Content-Type: application/xml; charset=utf-8\r\nContent-Length: {}\r\n\
             User-Agent: LosOS admin page\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
    );
}

#[derive(Debug)]
struct Note;

impl CloudWrite for Note {
    fn request(&self) -> String {
        "PUT /note".into()
    }

    fn describe(&self) -> String {
        "put note".into()
    }
}

#[test]
fn a_write_is_sent_as_it_wrote_itself() {
    assert_eq!(CloudRequest::Write(&Note).bytes(), b"PUT /note");
    assert_eq!(Note.describe(), "put note");
}
