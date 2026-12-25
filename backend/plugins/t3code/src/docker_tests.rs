use super::{Container, Life};
use crate::Number;
use serde_json::json;

#[test]
fn a_copys_container_has_its_name_and_its_label() {
    let seen = |name: &str, label: &str, state: &str| {
        Container::parse(&json!({
            "Names": [name], "Labels": { "losos.t3code": label }, "State": state
        }))
        .map(|container| (container.number(), container.life()))
    };
    let two = Number::new(2).unwrap();
    for (state, life) in [
        ("created", Life::Between),
        ("removing", Life::Between),
        ("running", Life::Running),
        ("exited", Life::Ended),
        ("dead", Life::Ended),
    ] {
        assert_eq!(seen("/t3code-2", "2", state), Some((two, life)), "{state}");
    }
    assert_eq!(seen("/other", "2", "running"), None);
    assert_eq!(seen("/t3code-3", "2", "running"), None);
    assert_eq!(seen("/t3code-99", "99", "running"), None);
    assert_eq!(Container::parse(&json!({ "Names": ["/t3code-2"] })), None);
}

#[test]
fn a_copys_disk_has_its_name_and_its_label() {
    let seen = |name: &str, label: &str| {
        Number::of_volume(&json!({ "Name": name, "Labels": { "losos.t3code": label } }))
    };
    assert_eq!(seen("t3code-2", "2"), Number::new(2));
    assert_eq!(seen("t3code-2", "3"), None);
    assert_eq!(seen("photos", "2"), None);
    assert_eq!(
        Number::of_volume(&json!({ "Name": "t3code-2", "Labels": null })),
        None
    );
}
