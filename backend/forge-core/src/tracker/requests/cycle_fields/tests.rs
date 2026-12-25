use super::*;

fn fields(starts: Option<&str>, ends: Option<&str>) -> CycleFields {
    CycleFields {
        name: None,
        starts: starts.map(Into::into),
        ends: ends.map(Into::into),
    }
}

#[test]
fn a_new_cycle_has_two_days_in_order() {
    let days = |starts, ends| {
        let fields = fields(starts, ends);
        fields
            .new_days()
            .map(|_| ())
            .map_err(|no| no.message().clone())
    };
    assert_eq!(days(Some("2026-11-01"), Some("2026-11-01")), Ok(()));
    assert_eq!(
        days(Some("2026-11-01"), None),
        Err("A cycle has a first and a last day.".into())
    );
    assert_eq!(
        days(Some("2026-11-01"), Some("soon")),
        Err("A cycle starts and ends on a day, YYYY-MM-DD.".into())
    );
    assert_eq!(
        days(Some("2026-11-02"), Some("2026-11-01")),
        Err("A cycle ends after it starts.".into())
    );
}

#[test]
fn a_changed_day_is_held_against_the_other() {
    let old = Cycle::build()
        .id(1)
        .project_id(1)
        .number(1)
        .name(String::new())
        .starts("2026-11-01".into())
        .ends("2026-11-14".into())
        .done();
    assert_eq!(fields(None, None).check_edit(&old), Ok(()));
    assert!(fields(Some("2026-11-15"), None).check_edit(&old).is_err());
    assert!(fields(None, Some("2026-10-31")).check_edit(&old).is_err());
}
