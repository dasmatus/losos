use super::*;

#[test]
fn answers_are_read_by_status() {
    assert_eq!(classify(200, r#"{"id": 1}"#), Answer::Ok(json!({"id": 1})));
    assert_eq!(classify(201, "not json"), Answer::Ok(Value::Null));
    assert_eq!(
        classify(404, r#"{"message":"user does not exist"}"#),
        Answer::Missing
    );
    assert_eq!(
        classify(
            409,
            r#"{"message":"The repository with the same name already exists."}"#
        ),
        Answer::Exists
    );
    assert_eq!(
        classify(422, r#"{"message":"password is too short"}"#),
        Answer::Refused {
            status: 422,
            message: "password is too short".into()
        }
    );
    assert_eq!(
        classify(500, ""),
        Answer::Refused {
            status: 500,
            message: "LosOS Repos answered 500".into()
        }
    );
}

#[test]
fn the_repo_config_derives_its_urls() {
    let c = RepoConfig {
        owner: "notshared".into(),
        name: "losos-config".into(),
        git_url: "http://127.0.0.1:3000".into(),
        token_file: "/var/lib/losos-repos/admin-token".into(),
        remote_url: None,
    };
    assert_eq!(
        c.remote(),
        "http://127.0.0.1:3000/notshared/losos-config.git"
    );
    assert_eq!(c.page_url(), "/repos/notshared/losos-config");
    assert!(c.via_server());
    let seam = RepoConfig {
        remote_url: Some("/tmp/bare.git".into()),
        ..c
    };
    assert_eq!(seam.remote(), "/tmp/bare.git");
    assert!(!seam.via_server());
}
