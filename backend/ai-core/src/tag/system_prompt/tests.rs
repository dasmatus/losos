use super::super::fixtures::Garden;
use super::super::State;
use super::*;

#[test]
fn the_prompt_carries_the_nogos_and_the_skills() {
    let state = State::seeded();
    let out = SystemPrompt {
        assistant: Some(&state.assistants()[0]),
        skills: &state.skills()[..1],
        lang: "sk",
    }
    .text();
    assert!(out.contains("Never call sudo"));
    assert!(out.contains("Never buy, sell"));
    assert!(out.contains("notshared"));
    assert!(out.contains("Write in Slovak.- never call sudo"));
    assert!(out.contains("<skill title=\"Find where I wrote it\">"));
}

#[test]
fn a_persona_comes_last_and_an_unnamed_ask_is_the_builtins() {
    let mut gardener = Garden::gardener();
    gardener.set_prompt("Talk about plants.".into());
    let of = |assistant| SystemPrompt {
        assistant,
        skills: &[],
        lang: "en",
    };
    let own = of(Some(&gardener)).text();
    assert!(own.starts_with("Gardener is the assistant"));
    assert!(own.ends_with("(still bound by the lines above):\nTalk about plants."));
    let plain = of(None).text();
    assert!(plain.contains("LosOS Tag is the assistant"));
    // A call's question has no material: the model answers what it knows.
    assert!(plain.contains("any other question from what you know"));
}
