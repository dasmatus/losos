//! `only`: the terminal client's `losos cloud setup` and `losos repos setup`
//! ask for one credential, and the other app is not asked at all.

use super::Backups;
use crate::fake::FakeLosos;
use crate::people::{Person, OWNER};

fn owner() -> Person {
    Person {
        name: "matus".to_string(),
        display_name: String::new(),
        groups: vec![OWNER.to_string()],
    }
}

fn both_up() -> FakeLosos {
    let mut appliance = FakeLosos::new().with_config_repo();
    appliance.state.claimed = true;
    appliance.cloud_answers.push_back((
        200,
        br#"{"ocs":{"meta":{"status":"ok"},"data":{"apppassword":"AbCd-EfGh-1234"}}}"#.to_vec(),
    ));
    appliance.git_routes.insert(
        "POST /api/v1/admin/users/notshared/tokens".to_string(),
        (
            201,
            r#"{"id":3,"name":"LosOS on laptop","token":"9f8e7d6c5b4a"}"#.to_string(),
        ),
    );
    appliance
}

#[test]
fn only_the_cloud_leaves_losos_repos_alone() {
    let mut appliance = both_up();
    let person = owner();
    let out = Backups::mint(&mut appliance, &person, "laptop", Some("cloud")).unwrap();
    assert_eq!(out["cloud"]["appPassword"], "AbCd-EfGh-1234");
    assert!(out["repos"].is_null());
    assert!(out.get("reposOff").is_none(), "{out}");
    assert!(appliance.git_calls.is_empty(), "{:?}", appliance.git_calls);
}

#[test]
fn only_repos_leaves_losos_cloud_alone() {
    let mut appliance = both_up();
    let person = owner();
    let out = Backups::mint(&mut appliance, &person, "laptop", Some("repos")).unwrap();
    assert_eq!(out["repos"]["token"], "9f8e7d6c5b4a");
    assert!(out["cloud"].is_null());
    assert!(
        appliance.cloud_calls.is_empty(),
        "{:?}",
        appliance.cloud_calls
    );
}

#[test]
fn only_repos_on_a_box_without_losos_repos_says_so() {
    let mut appliance = FakeLosos::new();
    appliance.state.claimed = true;
    let person = owner();
    let out = Backups::mint(&mut appliance, &person, "laptop", Some("repos")).unwrap();
    assert_eq!(out["reposOff"], true);
    assert!(
        appliance.cloud_calls.is_empty(),
        "{:?}",
        appliance.cloud_calls
    );
}

#[test]
fn the_body_is_read_strictly() {
    use super::ask::Ask;
    let ask = Ask::read(br#"{"device":"laptop","only":"repos"}"#).unwrap();
    assert_eq!((ask.device.as_str(), ask.only()), ("laptop", Some("repos")));
    assert_eq!(Ask::read(br#"{"device":"laptop"}"#).unwrap().only(), None);
    assert!(Ask::read(br#"{"device":"laptop","only":"mail"}"#).is_none());
    assert!(Ask::read(b"[]").is_none());
}
