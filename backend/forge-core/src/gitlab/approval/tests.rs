use super::Approvals;
use crate::records::ReviewState;
use serde_json::json;

#[test]
fn an_approval_is_a_review() {
    let approvals = json!({ "approved_by": [
        { "user": { "username": "eva" }, "approved_at": "2026-01-02T00:00:00.000Z" },
        { "user": { "username": "ivan" } },
    ] });
    let approvals: Approvals = serde_json::from_value(approvals).unwrap();
    let reviews = approvals.reviews("aaaa", "2026-01-05T00:00:00Z");
    assert_eq!(reviews[0].state(), Some(ReviewState::Approved));
    assert_eq!((reviews[0].author(), reviews[0].commit()), ("eva", "aaaa"));
    assert_eq!(reviews[0].submitted_at(), Some("2026-01-02T00:00:00Z"));
    assert_eq!(reviews[1].submitted_at(), Some("2026-01-05T00:00:00Z"));
}
