use super::super::{Client, Grant};
use super::{Duration, KeptGrants, KeptLimit};

fn grant(person: &str) -> Grant {
    Grant::new(person.into(), Client::Companion)
}

#[test]
fn a_full_table_loses_the_stale_then_the_soonest_not_everything() {
    let now = Duration::from_secs(1_000);
    let keep = Duration::from_secs(u64::from(KeptLimit::Seconds.value()));
    let most = usize::from(KeptLimit::Answers.value());
    // Full, with one expired entry: the expired one goes and every live
    // one stays.
    let mut kept = KeptGrants::default();
    for slot in 0..u8::MAX {
        kept.0.insert(
            [slot; 32],
            (
                grant("matus"),
                now + keep + Duration::from_secs(slot.into()),
            ),
        );
    }
    kept.0.insert(
        [0xff; 32],
        (
            grant("stale"),
            now.checked_sub(Duration::from_secs(1)).unwrap(),
        ),
    );
    assert_eq!(kept.0.len(), most);
    kept.make_room(now);
    assert_eq!(kept.0.len(), most - 1);
    assert!(!kept.0.contains_key(&[0xff; 32]));
    assert!(kept.0.contains_key(&[0; 32]) && kept.0.contains_key(&[254; 32]));
    // Nothing expired: the grant that would run out soonest goes, one
    // slot at a time, and the rest of the table is untouched.
    kept.0.insert(
        [0xff; 32],
        (grant("late"), now + keep + Duration::from_secs(1000)),
    );
    assert_eq!(kept.0.len(), most);
    kept.make_room(now);
    assert_eq!(kept.0.len(), most - 1);
    assert!(!kept.0.contains_key(&[0; 32]), "the soonest was given up");
    assert!(kept.0.contains_key(&[1; 32]) && kept.0.contains_key(&[0xff; 32]));
}

#[test]
fn an_answer_lasts_a_minute_and_never_past_its_token() {
    let mut kept = KeptGrants::default();
    let start = Duration::from_secs(5);
    kept.keep([1; 32], grant("eva"), 3_600, start);
    kept.keep([2; 32], grant("eva"), 10, start);
    assert!(kept.recall(&[1; 32], Duration::from_secs(64)).is_some());
    assert!(kept.recall(&[1; 32], Duration::from_secs(65)).is_none());
    assert!(kept.recall(&[2; 32], Duration::from_secs(14)).is_some());
    assert!(kept.recall(&[2; 32], Duration::from_secs(15)).is_none());
}
