use super::*;
use crate::tracker::records::WorkflowState;

#[test]
fn columns_are_read_for_what_they_mean() {
    let category_of = Column::category_of;
    assert_eq!(category_of("Nápady", false, true), Category::Backlog);
    assert_eq!(category_of("Up next", false, false), Category::Unstarted);
    assert_eq!(category_of("Waiting", false, false), Category::Started);
    assert_eq!(category_of("Anything", true, false), Category::Done);
    assert_eq!(category_of("Erledigt", false, false), Category::Done);
}

#[test]
fn a_column_finds_its_state_by_name_then_by_meaning() {
    let state = |id, name: &str, category| {
        WorkflowState::build()
            .id(id)
            .project_id(1)
            .name(name.into())
            .category(category)
            .color(String::new())
            .position(id)
            .done()
    };
    let flow = [
        state(1, "Backlog", Category::Backlog),
        state(2, "Waiting", Category::Unstarted),
        state(3, "Done", Category::Done),
    ];
    let found = |title: &str| {
        let column = Column {
            id: 1,
            title: title.into(),
            state: None,
        };
        column.state_in(&flow, false).map(WorkflowState::id)
    };
    assert_eq!(found(" waiting "), Some(2));
    assert_eq!(found("Hotovo"), Some(3));
    assert_eq!(found("Doing"), Some(1));
}
