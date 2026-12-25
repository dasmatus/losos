use super::*;
use crate::tracker::records::WorkflowState;
use crate::tracker::sample::Sample;

fn read(json: &str) -> StateFields {
    serde_json::from_str(json).unwrap()
}

#[test]
fn a_new_state_has_a_name_and_a_category() {
    let new = |json: &str| read(json).new_state();
    assert_eq!(
        new(r#"{"name":" QA ","category":"started"}"#),
        Ok(("QA".into(), Category::Started))
    );
    assert_eq!(new("{}"), Err(Refusal::bad("A state needs a name.")));
    assert_eq!(
        new(r#"{"name":"QA","category":"later","color":"red"}"#),
        Err(Refusal::bad(
            "A state is backlog, unstarted, started, done or canceled."
        ))
    );
    assert_eq!(
        read(r#"{"name":"","color":"red"}"#).changed_name(),
        Err(Refusal::bad("A colour is #rrggbb."))
    );
}

#[test]
fn a_deleted_state_leaves_its_issues_to_another() {
    let flow = [
        Sample::state(1, Category::Started),
        Sample::state(2, Category::Started),
        Sample::state(3, Category::Done),
    ];
    let heir = |into, id| {
        let asked = StateFields {
            into,
            ..StateFields::default()
        };
        asked.heir(&flow, id).map(WorkflowState::id)
    };
    let unsaid = Refusal::bad("Say which state its issues move to.");
    assert_eq!(heir(None, 1), Ok(2));
    assert_eq!(heir(Some(3), 1), Ok(3));
    assert_eq!(heir(Some(1), 1), Err(unsaid.clone()));
    assert_eq!(heir(None, 3), Err(unsaid));
    assert_eq!(heir(None, 9), Err(Refusal::missing("state")));
    assert_eq!(
        heir(Some(1), 3),
        Err(Refusal::bad(
            "A workflow keeps one state of each closed kind."
        ))
    );
}
