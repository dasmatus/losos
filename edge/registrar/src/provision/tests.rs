use super::*;

#[test]
fn the_committed_list_parses_and_names_the_owner_by_id() {
    let list = Operators::committed().expect("operators.json");
    let matus = list.find(330_471_626).expect("Matus is listed");
    assert_eq!(matus.github_login, "dasmatus");
    assert!(list.find(1).is_none());
}

#[test]
fn a_malformed_list_is_refused_rather_than_admitting_nobody() {
    assert!(Operators::parse(r#"{"operators": []}"#).is_err());
    assert!(Operators::parse(r#"{"operators": [{"github_id": 0, "github_login": "x"}]}"#).is_err());
    assert!(Operators::parse(
        r#"{"operators": [{"github_id": 7, "github_login": "a"}, {"github_id": 7, "github_login": "b"}]}"#
    )
    .is_err());
    assert!(Operators::parse(r#"{"operators": [{"github_id": 7, "github_login": " "}]}"#).is_err());
    let ok = Operators::parse(r#"{"operators": [{"github_id": 7, "github_login": "a"}]}"#).unwrap();
    assert_eq!(ok.github_oauth_client_id, "");
}
