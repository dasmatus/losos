use super::GitOp;
use alloc::string::{String, ToString};
use serde_json::{json, Value};

#[test]
fn requests_are_the_admin_routes() {
    let op = GitOp::EnsureUser {
        login: "notshared".into(),
        full_name: "Jana Novak".into(),
        email: String::new(),
        admin: Some(true),
    };
    assert_eq!(
        op.route(),
        ("PUT", "/api/v1/admin/users/notshared".to_string())
    );
    let body: Value = serde_json::from_str(&op.body().unwrap()).unwrap();
    assert_eq!(body["admin"], true);
    assert_eq!(body["full_name"], "Jana Novak");
    let op = GitOp::EnsureUser {
        login: "jana".into(),
        full_name: String::new(),
        email: String::new(),
        admin: None,
    };
    let body: Value = serde_json::from_str(&op.body().unwrap()).unwrap();
    assert!(
        body.get("admin").is_none(),
        "an unsaid admin flag is left as it is"
    );

    let op = GitOp::EnsureRepo {
        owner: "notshared".into(),
        name: "losos-config".into(),
        branch: "main".into(),
    };
    assert_eq!(
        op.route(),
        (
            "PUT",
            "/api/v1/admin/users/notshared/repos/losos-config".to_string()
        )
    );
    let body: Value = serde_json::from_str(&op.body().unwrap()).unwrap();
    assert_eq!(body["private"], true, "the tunnel publishes /git/");
    assert_eq!(body["default_branch"], "main");

    let op = GitOp::CreateToken {
        login: "notshared".into(),
        name: "LosOS on laptop".into(),
        scopes: ["write:repository", "read:user"],
    };
    let body: Value = serde_json::from_str(&op.body().unwrap()).unwrap();
    assert_eq!(body["replace"], true);
    assert_eq!(body["scopes"], json!(["write:repository", "read:user"]));
    assert!(GitOp::ListRepos { login: "x".into() }.body().is_none());
    let search = GitOp::SearchRepos {
        login: "eva".into(),
        query: "notes & todo".into(),
        limit: 8,
    };
    assert_eq!(
        search.route(),
        (
            "GET",
            "/api/v1/repos/search?q=notes%20%26%20todo&limit=8".to_string()
        )
    );
    assert!(search.body().is_none());
    assert_eq!(search.acting_as(), Some("eva"));
    let smuggled = GitOp::SearchRepos {
        login: "eva\r\nX-Evil: 1".into(),
        query: String::new(),
        limit: 8,
    };
    assert_eq!(smuggled.acting_as(), None, "a header break never travels");
    assert_eq!(GitOp::ListRepos { login: "x".into() }.acting_as(), None);
}

/// Every kind of request, with the method, path, person and body it sends.
#[test]
fn every_request_is_sent_byte_for_byte() {
    let login = String::from("eva");
    let owner = String::from("notshared");
    let name = String::from("app-list");
    let user = |admin| GitOp::EnsureUser {
        login: login.clone(),
        full_name: "Eva".into(),
        email: "eva@box.local".into(),
        admin,
    };
    let sent = [
        user(None),
        user(Some(false)),
        GitOp::EnsureRepo {
            owner: owner.clone(),
            name: "losos-config".into(),
            branch: "main".into(),
        },
        GitOp::EnsureAppRepo {
            owner: owner.clone(),
            name: name.clone(),
        },
        GitOp::ListRepos {
            login: login.clone(),
        },
        GitOp::CreateToken {
            login: login.clone(),
            name: "LosOS on laptop".into(),
            scopes: ["write:repository", "read:user"],
        },
        GitOp::RepoAs {
            login: login.clone(),
            owner: owner.clone(),
            name: name.clone(),
        },
        GitOp::SetChatRoom {
            login: login.clone(),
            owner,
            name,
            room: "!a:box".into(),
        },
    ]
    .map(|op| {
        let (method, path) = op.route();
        let person = op.acting_as().unwrap_or("-");
        let body = op.body().unwrap_or_default();
        alloc::format!("{method} {path} {person} {body}")
    });
    assert_eq!(
        sent,
        [
            r#"PUT /api/v1/admin/users/eva - {"full_name":"Eva","email":"eva@box.local"}"#,
            r#"PUT /api/v1/admin/users/eva - {"full_name":"Eva","email":"eva@box.local","admin":false}"#,
            r#"PUT /api/v1/admin/users/notshared/repos/losos-config - {"private":true,"default_branch":"main","description":"This box's NixOS configuration. LosOS commits every change here; push to this branch and the box picks it up."}"#,
            r#"PUT /api/v1/admin/users/notshared/repos/app-list - {"private":true,"default_branch":"main","description":"An app of yours on this LosOS box. Push a change to app.jsx and the box checks it and runs it."}"#,
            "GET /api/v1/users/eva/repos - ",
            r#"POST /api/v1/admin/users/eva/tokens - {"name":"LosOS on laptop","scopes":["write:repository","read:user"],"replace":true}"#,
            "GET /api/v1/repos/notshared/app-list eva ",
            r#"PATCH /api/v1/repos/notshared/app-list eva {"chat_room":"!a:box"}"#,
        ]
    );
}

#[test]
fn a_name_no_header_can_carry_acts_as_nobody() {
    for login in ["", "eva novak", "éva", "eva:1"] {
        let op = GitOp::RepoAs {
            login: login.into(),
            owner: "notshared".into(),
            name: "x".into(),
        };
        assert_eq!(op.acting_as(), None, "{login:?}");
    }
}
