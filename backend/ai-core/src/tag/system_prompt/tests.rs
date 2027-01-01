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
    assert!(out.contains("Write in Slovak.\n"));
    assert!(out.contains("\n- never call sudo"));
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

#[test]
fn every_assistant_knows_what_the_confidentiality_check_flags() {
    let out = SystemPrompt {
        assistant: None,
        skills: &[],
        lang: "en",
    }
    .text();
    for ground in [
        "health",
        "religion",
        "criminal records",
        "birth numbers",
        "bank account",
        "tax matters",
        "NDA secrets",
        "inside information",
        "passwords",
    ] {
        assert!(out.contains(ground), "{ground}");
    }
    assert!(out.contains("your reasoning as well as your reply"));
}
