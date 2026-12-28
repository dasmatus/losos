use super::*;
use alloc::vec;

fn state(id: i64, category: Category) -> WorkflowState {
    WorkflowState::build()
        .id(id)
        .project_id(1)
        .name(category.as_str().into())
        .category(category)
        .color(String::new())
        .position(id)
        .done()
}

#[test]
fn words_are_trimmed_and_measured() {
    assert_eq!(Asked::title("  Disk "), Ok("Disk".to_string()));
    assert_eq!(Asked::title(" "), Err("An issue needs a title.".into()));
    assert!(Asked::title(&"ž".repeat(255)).is_ok());
    assert_eq!(
        Asked::title(&"ž".repeat(256)),
        Err("A title is at most 255 characters.".into())
    );
    assert!(Asked::body(&"x".repeat(200_000)).is_ok());
    assert!(Asked::body(&"x".repeat(200_001)).is_err());
}

#[test]
fn a_state_is_the_projects_own_and_beats_a_category() {
    let flow = [state(3, Category::Unstarted), state(5, Category::Done)];
    assert_eq!(Asked::state(&flow, Some(3), Some("done")), Ok(Some(3)));
    assert_eq!(Asked::state(&flow, None, Some("done")), Ok(Some(5)));
    assert_eq!(Asked::state(&flow, None, None), Ok(None));
    assert_eq!(
        Asked::state(&flow, Some(9), None),
        Err("That state is not in this project's workflow.".into())
    );
    assert_eq!(
        Asked::state(&flow, None, Some("later")),
        Err("\"later\" is not a category.".into())
    );
    assert_eq!(
        Asked::state(&flow, None, Some("started")),
        Err("This project's workflow has no such state.".into())
    );
}

#[test]
fn numbers_and_days_have_a_range() {
    assert_eq!(Asked::priority(4), Ok(4));
    assert!(Asked::priority(5).is_err());
    assert_eq!(Asked::estimate(None), Ok(None));
    assert_eq!(Asked::estimate(Some(1000)), Ok(Some(1000)));
    assert!(Asked::estimate(Some(-1)).is_err());
    assert_eq!(
        Asked::due(Some("2026-11-01")),
        Ok(Some("2026-11-01".into()))
    );
    assert_eq!(Asked::due(None), Ok(None));
    assert_eq!(
        Asked::due(Some("")),
        Err("A due date is a day, YYYY-MM-DD.".into())
    );
}

#[test]
fn labels_are_named_and_taken_off_by_name() {
    assert_eq!(Asked::label(" bug "), Ok("bug"));
    assert_eq!(
        Asked::label(""),
        Err("A label is 1 to 50 characters.".into())
    );
    let known = [Label::build()
        .id(7)
        .name("bug".into())
        .color(String::new())
        .description(String::new())
        .done()];
    let names = vec!["Bug".to_string(), "docs".to_string()];
    assert_eq!(Asked::removed(&known, &names), [7]);
}
