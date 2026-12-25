use super::*;
use serde_json::json;

fn read(json: &str) -> ViewFields {
    serde_json::from_str(json).unwrap()
}

#[test]
fn a_view_is_named_and_drawn_in_a_known_way() {
    let name = |json: &str| read(json).new_name();
    assert_eq!(name(r#"{"name":" Mine "}"#), Ok("Mine".into()));
    assert_eq!(name("{}"), Err(Refusal::bad("A view needs a name.")));
    assert_eq!(
        name(r#"{"layout":"map"}"#),
        Err(Refusal::bad("A view is a list or a board."))
    );
    assert_eq!(
        name(r#"{"groupBy":"due"}"#),
        Err(Refusal::bad(
            "A view groups by state, assignee, priority, project, cycle or none."
        ))
    );
}

#[test]
fn a_new_view_is_a_list_by_state_for_oneself() {
    let fields = read("{}");
    let query = fields.new_query();
    assert_eq!(query["assignee"], json!([]));
    let spec = fields.new_spec("Mine", &query);
    assert_eq!((spec.layout(), spec.group_by()), ("list", "state"));
    assert!(!spec.shared());
}

#[test]
fn a_change_keeps_what_it_does_not_name() {
    let old = View::build()
        .id(1)
        .owner("eva".into())
        .name("Mine".into())
        .query(json!({ "due": "week" }))
        .layout("board".into())
        .group_by("cycle".into())
        .shared(true)
        .created(String::new())
        .done();
    let fields = read(r#"{"layout":"list"}"#);
    let query = fields.changed_query(&old);
    assert_eq!(query, *old.query());
    let spec = fields.changed_spec(&old, None, &query);
    assert_eq!((spec.name(), spec.layout()), ("Mine", "list"));
    assert_eq!((spec.group_by(), spec.shared()), ("cycle", true));
    let query = read(r#"{"query":{"due":"any"}}"#).changed_query(&old);
    assert_eq!(query["due"], "any");
}
