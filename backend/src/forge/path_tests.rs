//! Owner and repository names that would lead out of the repositories
//! folder are refused before a path is built from them: by `create_repo`,
//! by every route that names a repository (the git and speedrun calls, the
//! API's delete and rename, the wiki), and for accounts from other boxes.

use actix_web::{http::Method, test as call, web, App};
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use std::path::Path;

use super::api::create_repo;
use super::db::{User, Visibility};
use super::server::State;
use super::test_box::{admin_token, state_at};

/// Names a path must never be built from.
fn hostile() -> [&'static str; 10] {
    [
        "..",
        ".",
        "../victim",
        "a/b",
        "/etc",
        "/tmp/x",
        "a\0b",
        "notes.wiki",
        "Notes.WIKI",
        "notes.wiki.git",
    ]
}

/// Every folder below `root`, as paths relative to it.
fn tree(root: &Path) -> Vec<String> {
    let mut out: Vec<String> = walkdir(root)
        .into_iter()
        .map(|p| p.strip_prefix(root).unwrap().display().to_string())
        .collect();
    out.sort();
    out
}

fn walkdir(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        if entry.file_type().unwrap().is_dir() {
            out.push(entry.path());
            if entry.path().extension().is_none_or(|e| e != "git") {
                out.extend(walkdir(&entry.path()));
            }
        }
    }
    out
}

fn make(state: &State, owner: &User, name: &str) -> anyhow::Result<super::db::Repo> {
    create_repo(state, owner, name, "", Visibility::Private, "main", false)
}

fn matus(state: &State) -> User {
    state.store().ensure_user("matus", "", "").unwrap()
}

#[test]
fn create_repo_refuses_every_name_that_leaves_the_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let state = state_at(&tmp.path().join("box"));
    let owner = matus(&state);
    let before = tree(tmp.path());
    for name in hostile() {
        assert!(make(&state, &owner, name).is_err(), "{name:?} was taken");
        assert!(state.store().repo("matus", name).unwrap().is_none());
    }
    assert_eq!(tree(tmp.path()), before, "a folder was made");
}

#[test]
fn an_account_from_another_box_owns_no_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let state = state_at(&tmp.path().join("box").join("state"));
    // A homeserver vouches for whatever local part it likes, `/` and `..`
    // included; the login is that address without the `@`.
    let eva = state
        .store()
        .ensure_remote_user("@../../victim:evil.example", "Eva")
        .unwrap();
    assert!(eva.login().contains(".."));
    let before = tree(tmp.path());
    assert!(make(&state, &eva, "notes").is_err());
    assert!(!tmp.path().join("box/victim@evil.example").exists());
    assert_eq!(tree(tmp.path()), before, "a folder was made");
}

fn enc(s: &str) -> String {
    utf8_percent_encode(s, NON_ALPHANUMERIC).to_string()
}

/// Each call that names a repository, for `owner`/`name` as sent. On the
/// git and speedrun calls `<name>.wiki` is the address of `<name>`'s wiki,
/// found by the record of `<name>`, so only the API is asked about those.
fn calls(owner: &str, name: &str) -> Vec<(Method, String)> {
    let at = format!("{}/{}", enc(owner), enc(name));
    let mut out = vec![
        (Method::GET, format!("/api/v1/repos/{at}")),
        (Method::DELETE, format!("/api/v1/repos/{at}")),
        (Method::GET, format!("/api/v1/repos/{at}/wiki")),
        (Method::PUT, format!("/api/v1/repos/{at}/wiki/pages/Home")),
    ];
    if losos_forge_core::Names::wiki_of(losos_forge_core::Names::strip_git(name)).is_none() {
        out.extend([
            (
                Method::GET,
                format!("/{at}/info/refs?service=git-upload-pack"),
            ),
            (Method::POST, format!("/{at}/git-receive-pack")),
            (Method::GET, format!("/{at}/speedrun/refs")),
        ]);
    }
    out
}

#[actix_web::test]
async fn routes_refuse_hostile_names_before_the_disk() {
    let tmp = tempfile::tempdir().unwrap();
    let state = state_at(&tmp.path().join("box"));
    make(&state, &matus(&state), "notes").unwrap();
    // What a `..` from the repositories folder would reach.
    std::fs::create_dir_all(tmp.path().join("box/victim.git")).unwrap();
    std::fs::create_dir_all(tmp.path().join("box/repositories/victim.git")).unwrap();
    let before = tree(tmp.path());
    let app = call::init_service(
        App::new()
            .app_data(web::Data::new(state))
            .configure(super::api::routes)
            .configure(super::transport::routes),
    )
    .await;
    let auth = format!("token {}", admin_token());
    for bad in hostile() {
        let mut asks = calls("matus", bad);
        asks.extend(calls(bad, "notes"));
        for (method, uri) in asks {
            let req = call::TestRequest::default()
                .method(method.clone())
                .uri(&uri)
                .insert_header(("authorization", auth.as_str()))
                .insert_header(("content-type", "application/json"))
                .set_payload(r#"{"text":"x"}"#)
                .to_request();
            let status = call::call_service(&app, req).await.status();
            assert!(!status.is_success(), "{method} {uri} answered {status}");
        }
        let rename = call::TestRequest::patch()
            .uri("/api/v1/repos/matus/notes")
            .insert_header(("authorization", auth.as_str()))
            .set_json(serde_json::json!({ "name": bad }))
            .to_request();
        let status = call::call_service(&app, rename).await.status();
        assert!(status.is_client_error(), "renamed to {bad:?}: {status}");
    }
    assert_eq!(tree(tmp.path()), before, "a folder moved");
}
