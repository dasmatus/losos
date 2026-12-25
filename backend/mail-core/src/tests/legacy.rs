//! What the copy from an older server takes.

use serde_json::json;

use crate::setup::Legacy;

#[test]
fn only_people_lososd_could_have_named_are_copied() {
    let listed = json!({ "data": { "items": [
        { "type": "individual", "name": "eva", "description": "Eva N." },
        { "type": "individual", "name": "bob" },
        { "type": "individual", "name": "../x" },
        { "type": "domain", "name": "box.home.arpa" },
        { "type": "individual" },
    ] } });
    let people = Legacy::people(&listed, |name| !name.contains('/'));
    assert_eq!(
        people,
        [
            ("eva".into(), "Eva N.".into()),
            ("bob".into(), "bob".into())
        ]
    );
}
