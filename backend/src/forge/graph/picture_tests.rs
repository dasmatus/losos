//! Pictures of other sites on a pull request's and an issue's page.

use actix_web::http::{header, StatusCode};
use actix_web::test::TestRequest;
use serde_json::json;
use std::fmt::Write as _;
use std::path::Path;

use super::test_app::Reply;
use super::tour::Tour;
use crate::forge::test_box::admin_token;

/// A box whose curl sends `body` for every address, and writes down each.
struct Site;

impl Site {
    fn sends(dir: &Path, body: &str) {
        let (path, log) = (dir.join("curl"), Self::log(dir));
        let script = format!(
            "#!/bin/sh\nfor last; do :; done\necho \"$last\" >> '{}'\nprintf '{body}\\n<<losos-outside>>200'\n",
            log.display()
        );
        std::fs::write(&path, script).unwrap();
        let mode = std::os::unix::fs::PermissionsExt::from_mode(0o755);
        std::fs::set_permissions(&path, mode).unwrap();
    }

    fn log(dir: &Path) -> std::path::PathBuf {
        dir.join("asked")
    }

    fn asked(dir: &Path) -> Vec<String> {
        let log = std::fs::read_to_string(Self::log(dir)).unwrap_or_default();
        log.lines().map(ToOwned::to_owned).collect()
    }
}

/// The picture at `url` on the page `of`, for `person`.
async fn picture(tour: &Tour, person: &str, of: &str, url: &str) -> Reply {
    let query = url.bytes().fold(String::new(), |mut all, byte| {
        let _ = write!(all, "%{byte:02X}");
        all
    });
    let request = TestRequest::get()
        .uri(&format!("/api/v1/{of}/picture?url={query}"))
        .insert_header(("host", "box.local"))
        .insert_header(("authorization", format!("token {}", admin_token())))
        .insert_header(("x-losos-as", person));
    tour.on().send(request).await
}

#[actix_web::test]
async fn the_box_reads_only_what_the_page_shows() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut tour, _) = Tour::opened(tmp.path()).await;
    Site::sends(tmp.path(), "GIF89a");
    let shown = "https://pages.example.org/shown.gif";
    let body = format!("Look: ![a bed]({shown})");
    let input = json!({ "title": "Plan", "head": "fix", "base": "main", "body": body });
    tour.notes("pullCreate", json!({ "input": input })).await;
    let page = "repos/eva/notes/issues/1";

    let reply = picture(&tour, "dan", page, shown).await;
    assert_eq!(reply.status(), StatusCode::OK);
    assert_eq!(
        reply.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/gif"
    );
    let again = picture(&tour, "eva", page, shown).await;
    assert_eq!(again.status(), StatusCode::OK);
    let other = picture(&tour, "eva", page, "https://pages.example.org/other.gif").await;
    assert_eq!(other.status(), StatusCode::NOT_FOUND);
    assert_eq!(
        Site::asked(tmp.path()),
        [shown],
        "asked once, and nothing else"
    );
}

#[actix_web::test]
async fn what_is_no_picture_is_not_passed_on() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut tour, _) = Tour::opened(tmp.path()).await;
    Site::sends(tmp.path(), "<!doctype html>");
    let url = "https://pages.example.org/page.png";
    let input = json!({ "title": "Plan", "head": "fix", "base": "main" });
    tour.notes("pullCreate", json!({ "input": input })).await;
    let say = json!({ "number": 1, "input": { "body": format!("![]({url})") } });
    tour.notes("repoCommentCreate", say).await;
    let reply = picture(&tour, "eva", "repos/eva/notes/issues/1", url).await;
    assert_eq!(reply.status(), StatusCode::NOT_FOUND);
    assert_eq!(Site::asked(tmp.path()), [url]);
}

#[actix_web::test]
async fn a_file_the_repository_has_comes_from_it() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut tour, _) = Tour::opened(tmp.path()).await;
    Site::sends(tmp.path(), "GIF89a");
    let commit = tour.write("fix", "docs/bed.png", "a picture");
    let short = &commit[..7];
    let url = format!("https://raw.githubusercontent.com/dasmatus/losos/{short}/docs/bed.png");
    let input = json!({ "title": "Plan", "head": "fix", "base": "main", "body": url });
    tour.notes("pullCreate", json!({ "input": input })).await;
    let reply = picture(&tour, "eva", "repos/eva/notes/issues/1", &url).await;
    assert_eq!(reply.status(), StatusCode::OK);
    assert_eq!(
        reply.headers().get(header::CONTENT_TYPE).unwrap(),
        "image/png"
    );
    assert_eq!(Site::asked(tmp.path()), [] as [String; 0]);
}

#[actix_web::test]
async fn an_issues_pictures_are_for_its_readers() {
    let tmp = tempfile::tempdir().unwrap();
    let mut tour = Tour::at(tmp.path()).await;
    Site::sends(tmp.path(), "GIF89a");
    let project = json!({ "input": { "name": "Beds", "key": "BED" } });
    tour.eva("projectCreate", project).await;
    let url = "https://pages.example.org/issue.gif";
    let issue = json!({ "project": "BED", "title": "Dry", "body": format!("![]({url})") });
    tour.eva("issueCreate", json!({ "input": issue })).await;
    let store = tour.on().state().store();
    store.ensure_user("dan", "", "").unwrap();
    let reply = picture(&tour, "eva", "tracker/issues/BED-1", url).await;
    assert_eq!(reply.status(), StatusCode::OK);
    let reply = picture(&tour, "dan", "tracker/issues/BED-1", url).await;
    assert_eq!(reply.status(), StatusCode::NOT_FOUND);
}
