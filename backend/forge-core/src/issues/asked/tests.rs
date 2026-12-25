use super::*;

#[test]
fn a_list_is_open_unless_asked_and_the_route_decides_the_kind() {
    let asked = |text: &str| serde_json::from_str::<IssueQuery>(text).unwrap();
    let found = |text: &str, pulls| {
        let filter = asked(text).filter(pulls).unwrap();
        (filter.closed(), filter.pulls())
    };
    assert_eq!(found("{}", None), (Some(false), None));
    assert_eq!(
        found(r#"{"state":"closed","type":"issues"}"#, None),
        (Some(true), Some(false))
    );
    assert_eq!(
        found(r#"{"state":"all","type":"pulls"}"#, None),
        (None, Some(true))
    );
    assert_eq!(
        found(r#"{"type":"x"}"#, Some(true)),
        (Some(false), Some(true))
    );
    let refused = |text: &str| asked(text).filter(None).unwrap_err().into_message();
    assert_eq!(
        refused(r#"{"state":"x","type":"y"}"#),
        "\"x\" is not open, closed or all."
    );
    assert_eq!(refused(r#"{"type":"y"}"#), "\"y\" is not issues or pulls.");
}
