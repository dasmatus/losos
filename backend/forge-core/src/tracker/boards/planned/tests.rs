use super::*;

#[test]
fn columns_come_first_and_what_is_missing_after() {
    let columns: Vec<Column> = ["To do", "Doing", "doing", " "]
        .into_iter()
        .map(|title| Column::build().id(1).title(title.into()).state(None).done())
        .collect();
    let plan = PlannedState::of_columns(&columns);
    let seen: Vec<(&str, Category, i64)> = plan
        .iter()
        .map(|s| (s.name.as_str(), s.category, s.position))
        .collect();
    assert_eq!(
        seen,
        [
            ("To do", Category::Unstarted, 0),
            ("Doing", Category::Started, 1),
            ("doing 3", Category::Started, 2),
            ("Column 4", Category::Started, 3),
            ("Done", Category::Done, 104),
            ("Canceled", Category::Canceled, 105),
        ]
    );
    assert_eq!((plan[0].color, plan[5].color), ("", "#9ca3af"));
}
