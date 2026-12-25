use super::Life;
use serde_json::json;

#[test]
fn a_containers_state_is_read_from_docker() {
    for (state, life) in [
        ("created", Life::Between),
        ("removing", Life::Between),
        ("running", Life::Running),
        ("exited", Life::Ended),
        ("dead", Life::Ended),
    ] {
        let seen = json!({ "State": { "Status": state } });
        assert_eq!(Life::parse(&seen), Some(life), "{state}");
    }
    assert_eq!(Life::parse(&json!({ "State": {} })), None);
}
