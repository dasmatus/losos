use super::*;
use crate::tracker::Category;
use alloc::string::ToString;

#[test]
fn each_detail_keeps_its_keys_in_order() {
    assert_eq!(
        Detail::moved(None::<i64>, Some(3)).to_string(),
        r#"{"from":null,"to":3}"#
    );
    assert_eq!(
        Detail::priority(0, 1).to_string(),
        r#"{"from":"none","to":"urgent"}"#
    );
    let state = |name: &str, category| {
        WorkflowState::build()
            .id(1)
            .project_id(1)
            .name(name.into())
            .category(category)
            .color(String::new())
            .position(0)
            .done()
    };
    let (todo, done) = (
        state("Todo", Category::Unstarted),
        state("Shipped", Category::Done),
    );
    assert_eq!(
        Detail::state(&todo, &done).to_string(),
        r#"{"from":"Todo","to":"Shipped","category":"done"}"#
    );
    let mention = Mention::build()
        .kind("pull")
        .target("7")
        .title("Fix")
        .closes(true)
        .done();
    assert_eq!(
        Detail::link(&mention, "eva", "site").to_string(),
        r#"{"kind":"pull","repo":"eva/site","target":"7","title":"Fix"}"#
    );
}

#[test]
fn a_long_comment_is_kept_short() {
    let detail = Detail::comment(4, &"ž".repeat(200));
    assert_eq!(detail["comment"], 4);
    assert_eq!(detail["excerpt"], "ž".repeat(140));
}
