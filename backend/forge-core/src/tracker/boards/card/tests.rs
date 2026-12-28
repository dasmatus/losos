use super::*;

fn card(position: i64) -> Card {
    Card {
        id: 1,
        column_id: 10,
        position,
        title: "Plant tomatoes".into(),
        description: "After the frost.".into(),
        due: Some(1_762_000_000),
        link: None,
        archived: true,
        created: 0,
        updated: 0,
        done_at: None,
    }
}

#[test]
fn a_card_is_an_issue_with_its_place_people_and_day() {
    let issue = card(0).issue(3, &[7, 8], Vec::new());
    assert_eq!(*issue.title(), "Plant tomatoes");
    assert_eq!((issue.state_id(), issue.assignee_id()), (Some(3), Some(7)));
    assert_eq!(issue.due().as_deref(), Some("2025-11-01"));
    assert_eq!(card(3).sort().to_bits(), 3072.0f64.to_bits());
    assert_eq!(card(-2).sort().to_bits(), (-2048.0f64).to_bits());
}

#[test]
fn only_an_unfinished_card_put_away_was_dropped() {
    assert!(card(0).dropped("started"));
    assert!(!card(0).dropped("done"));
    let kept = Card {
        archived: false,
        ..card(0)
    };
    assert!(!kept.dropped("started"));
}
