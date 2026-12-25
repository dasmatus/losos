use super::*;

#[test]
fn two_issues_and_a_known_kind() {
    let relation = |kind: &str| NewRelation {
        kind: kind.into(),
        other: "LOS-9".into(),
    };
    assert_eq!(relation("blocked_by").check(1, 2), Ok(()));
    assert_eq!(
        relation("likes").check(1, 1),
        Err(Refusal::bad("An issue cannot be related to itself."))
    );
    assert_eq!(
        relation("duplicated_by").check(1, 2),
        Err(Refusal::bad(
            "A relation is blocks, blocked_by, relates or duplicates."
        ))
    );
    assert_eq!(
        relation("blocks").no_other(),
        Refusal::bad("There is no issue LOS-9.")
    );
}
