use alloc::string::String;
use alloc::vec::Vec;

use serde::Deserialize;
use serde_json::json;

use super::Sent;

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Asked {
    name: String,
    #[serde(default)]
    note: String,
    #[serde(default)]
    inside: Vec<Asked>,
}

#[test]
fn a_null_key_is_one_left_out_at_any_depth() {
    let said = json!({
        "name": "a", "note": null, "other": null,
        "inside": [{ "name": "b", "note": null, "inside": null }],
    });
    let left_out = json!({ "name": "a", "inside": [{ "name": "b" }] });
    assert_eq!(
        Sent::<Asked>::read(said).unwrap(),
        serde_json::from_value(left_out).unwrap()
    );
}

#[test]
fn what_was_wrong_without_the_nulls_still_is() {
    assert!(Sent::<Asked>::read(json!({ "name": null })).is_err());
    assert!(Sent::<Asked>::read(json!({ "name": "a", "other": 1 })).is_err());
    assert!(serde_json::from_str::<Sent<Asked>>("{\"name\": \"a\", \"note\": 1}").is_err());
    // An item of a list is not a key.
    assert!(Sent::<Asked>::read(json!({ "name": "a", "inside": [null] })).is_err());
}
