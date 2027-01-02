use super::{Ends, Request};
use crate::records::ReviewState;
use serde_json::{json, Value};

fn request(state: &str, from: &Value) -> Request {
    let end = |repository: &Value| json!({ "branch": { "name": "early" }, "commit": { "hash": "abc123" }, "repository": repository });
    let ours = json!({ "full_name": "eva/garden" });
    serde_json::from_value(json!({
        "id": 3, "title": "Plant earlier", "description": "", "state": state, "comment_count": 1,
        "author": { "display_name": "Eva Nova", "nickname": "eva" },
        "source": end(from), "destination": end(&ours), "merge_commit": { "hash": "def456" },
        "participants": [
            { "user": { "nickname": "ivan" }, "state": "approved", "participated_on": "2026-01-02T00:00:00.5+00:00" },
            { "user": { "nickname": "jana" }, "state": null },
        ],
        "created_on": "2026-01-01T00:00:00.123456+00:00", "updated_on": "2026-01-03T00:00:00+00:00",
    }))
    .unwrap()
}

#[test]
fn a_merged_one_becomes_one_of_ours() {
    let merged = request("MERGED", &json!({ "full_name": "eva/garden" }));
    assert_eq!(
        merged.commits(),
        [Some("abc123"), Some("abc123"), Some("def456")]
    );
    let reviews = merged.reviews("abc");
    assert_eq!(reviews.len(), 1);
    assert_eq!(reviews[0].state(), Some(ReviewState::Approved));
    let pull = merged.pull(Ends::new("aaaa".into(), "bbbb".into(), Some("cccc".into())));
    assert!(pull.is_merged() && !pull.is_open());
    assert_eq!(
        (pull.head(), pull.base(), pull.merge_commit()),
        ("aaaa", "bbbb", Some("cccc"))
    );
    assert_eq!((pull.author(), pull.branch().as_str()), ("eva", "early"));
    assert_eq!(pull.merged_at().as_deref(), Some("2026-01-03T00:00:00Z"));
}

#[test]
fn one_from_a_fork_is_known() {
    let open = request("OPEN", &json!({ "full_name": "ivan/garden" }));
    assert!(open.is_open() && open.is_from_a_fork());
    assert!(request("OPEN", &Value::Null).is_from_a_fork());
}
