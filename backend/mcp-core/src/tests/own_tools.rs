use serde_json::json;

use crate::envelope::Envelope;
use crate::tools::Tool;
use crate::written::Written;

#[test]
fn the_digest_is_canonical_and_short() {
    // Worked out apart from this code: printf '{"a":1}' | sha256sum.
    assert_eq!(
        Envelope::digest(&json!({ "a": 1 })),
        "sha256:015abd7f5cc57a2dd94b7590f04ad8084273905ee33ec5cebeae62276a97f862"
    );
    let one = json!({ "a": 1 });
    let two = json!({ "a": 2 });
    assert_ne!(Envelope::digest(&one), Envelope::digest(&two));
}

#[test]
fn matched_takes_the_tools_own_entry() {
    let list = json!([ { "name": "a" }, { "name": "b" } ]);
    let name = json!("b");
    assert_eq!(
        Written::matched(&list, &[("name", &name)]).unwrap(),
        json!({ "name": "b" })
    );
    let name = json!("missing");
    assert!(Written::matched(&list, &[("name", &name)]).is_none());
    // No keys at all: the first entry, the tool's own whole answer.
    assert_eq!(
        Written::matched(&list, &[]).unwrap(),
        json!({ "name": "a" })
    );
}

#[test]
fn a_write_is_told_from_the_boxs_own_state() {
    let tools = Tool::all();
    let named = |name: &str| tools.iter().find(|tool| tool.name() == name).unwrap();
    let state = json!({
        "clearance": "internal",
        "skills": [{ "slug": "tax", "display": "Tax" }],
    });
    let written = |name: &str, args| {
        let answer = json!({ "ok": true });
        Written::new(named(name), &args, answer, &state).document()
    };
    let kept = json!({ "slug": "tax", "display": "Tax" });
    assert_eq!(written("tag_skill", json!({ "slug": "tax" })), (kept, true));
    assert_eq!(
        written("tag_skill", json!({ "slug": "no" })),
        (json!({}), false)
    );
    assert_eq!(
        written("tag_clearance", json!({})),
        (json!("internal"), true)
    );
}
