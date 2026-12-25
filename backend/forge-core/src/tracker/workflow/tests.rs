use super::*;
use alloc::vec::Vec;

fn flow() -> Vec<WorkflowState> {
    (1..)
        .zip(StartState::all())
        .map(|(id, state)| {
            WorkflowState::build()
                .id(id)
                .project_id(1)
                .name(state.name.into())
                .category(state.category)
                .color(state.color.into())
                .position(id)
                .done()
        })
        .collect()
}

#[test]
fn a_pull_request_goes_to_review_or_what_is_started() {
    let mut flow = flow();
    assert_eq!(*WorkflowState::review(&flow).unwrap().name(), "In Review");
    flow.retain(|s| *s.name() != "In Review");
    assert_eq!(*WorkflowState::review(&flow).unwrap().name(), "In Progress");
    flow.retain(|s| s.category() != Category::Started);
    assert_eq!(WorkflowState::review(&flow), None);
}

#[test]
fn a_new_issue_is_stamped_for_its_category_only() {
    let done = Stamps::new(Category::Done, "now");
    assert_eq!(done.completed.as_deref(), Some("now"));
    assert_eq!((done.started, done.canceled), (None, None));
    assert_eq!(Stamps::new(Category::Backlog, "now").completed, None);
}
