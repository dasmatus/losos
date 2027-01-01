use super::super::fixtures::Garden;
use super::*;
use serde_json::json;

#[test]
fn a_turn_takes_the_assistants_own_setup() {
    let mut state = State::seeded();
    state.assistants_mut().push(
        Garden::gardener()
            .with_model(" gemma3:1b ".into())
            .with_clearance(Visibility::Public),
    );
    let mut ask = Garden::ask(1, "tag-gardener", "hi");
    ask.set_material(Some(json!({ "hits": [], "skills": ["plan"] })));
    let runner = Runner::default().with_model(Some("qwen3.5:2b".into()));
    let setup = TurnSetup::of(&state, &ask).unwrap();
    assert_eq!(setup.clearance, Visibility::Public);
    assert_eq!(setup.model(&runner).as_deref(), Some("gemma3:1b"));
    assert!(setup
        .system_prompt("What is planned?", "en")
        .contains("<skill title=\"Plan it\">"));

    let greeting = setup.system_prompt("hi", "en");
    assert!(greeting.starts_with("You are Gardener,") && !greeting.contains("<skill"));

    ask.set_assistant("tag-losos-tag".into());
    let setup = TurnSetup::of(&state, &ask).unwrap();
    assert_eq!(setup.model(&runner).as_deref(), Some("qwen3.5:2b"));

    ask.set_material(Some(json!({ "skills": ["dance"] })));
    assert_eq!(
        TurnSetup::of(&state, &ask),
        Err("no such skill: dance".into())
    );
}
