use super::GitOp;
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
    };
    let body: Value = serde_json::from_str(&op.body().unwrap()).unwrap();
    assert_eq!(body["replace"], true);
    assert_eq!(body["scopes"], json!(crate::devices::GIT_SCOPES));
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
