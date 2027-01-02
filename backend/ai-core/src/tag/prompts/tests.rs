//! What the mesh's head may read of an ask, and what stays on the box.

use super::super::fixtures::Garden;
use super::super::ring::{CacheEvent, Ring};
use super::super::State;
use super::*;
use serde_json::json;

/// Eva's own ask, with what a search found for it.
fn ask(assistant: &str) -> Job {
    let mut job = Garden::ask(1, assistant, "What do I owe?");
    job.set_room(Some("!room:box.local".into()));
    job.set_material(Some(json!({ "hits": [
        { "path": "tax.md", "snippet": ["412 euro"], "source": "cloud" },
        { "path": "!room:box.local", "snippet": ["a quoted answer"], "source": "chat" },
    ] })));
    job
}

fn said(heard: &mut Ring, sender: &str, text: &str) {
    heard.remember(
        CacheEvent::build()
            .id(format!("{sender}{text}"))
            .room("!room:box.local".into())
            .sender(sender.into())
            .sender_name("someone".into())
            .text(text.into())
            .done(),
    );
}

fn read(heard: &Ring, ask: &Job, clearance: Visibility) -> Prompts {
    let state = State::seeded();
    let talk = RoomTalk::new(&state, heard);
    Prompts::of(&talk, ask, "you are tag", clearance)
}

#[test]
fn an_unclassified_answer_stays_on_the_box() {
    let mut old = ask("tag-gardener");
    assert!(old.may_leave_the_box(), "a person's own question");
    // A handoff an earlier version queued says nothing of its source.
    old.set_handoffs(1);
    let kept = serde_json::to_value(&old).unwrap();
    assert!(kept.get("question_from").is_none());
    let read: Job = serde_json::from_value(kept).unwrap();
    assert!(!read.may_leave_the_box());
}

#[test]
fn a_public_prompt_leaves_without_what_assistants_said() {
    let mut heard = Ring::default();
    said(&mut heard, "@eva:box.local", "the ferry is late");
    let mut asked = ask("tag-gardener");
    asked.set_material(None);
    let alone = read(&heard, &asked, Visibility::Public);
    assert_eq!(alone.made_from(false), MadeFrom::Public);
    assert_eq!(alone.made_from(true), MadeFrom::Guarded, "a tool answered");

    said(&mut heard, "@tag-losos-tag", "Eva's balance is 9000");
    let prompts = read(&heard, &ask("tag-gardener"), Visibility::Public);
    let mesh = prompts.mesh.as_ref().unwrap();
    assert!(mesh.contains("the ferry is late") && mesh.contains("412 euro"));
    assert!(!mesh.contains("9000") && !mesh.contains("a quoted answer"));
    assert!(prompts.local.contains("9000") && prompts.local.contains("a quoted answer"));
    assert_eq!(prompts.made_from(false), MadeFrom::Guarded);
}

#[test]
fn a_graded_prompt_leaves_as_the_question_alone() {
    let asked = ask("tag-losos-tag");
    let prompts = read(&Ring::default(), &asked, Visibility::Internal);
    let alone = "you are tag\n\n<material></material>\n\nQuestion: What do I owe?";
    assert_eq!(prompts.mesh.as_deref(), Some(alone));
    assert!(prompts
        .local
        .contains("tax.md\n412 euro\n\n!room:box.local"));
    assert!(!prompts.local.contains("you are tag"));
    assert_eq!(prompts.system, "you are tag");
    assert!(prompts.has_material);
}

#[test]
fn a_greeting_reads_nothing_that_was_found() {
    let mut hello = Garden::ask(1, "tag-gardener", "yo");
    hello.set_material(Some(
        json!({ "hits": [{ "path": "tax.md", "snippet": ["412 euro"] }] }),
    ));
    let prompts = read(&Ring::default(), &hello, Visibility::Public);
    assert!(prompts.small_talk && !prompts.has_material);
    assert_eq!(prompts.local, "yo");
    assert_eq!(prompts.mesh.as_deref(), Some("you are tag\n\nyo"));
    assert_eq!(prompts.made_from(false), MadeFrom::Public);
}
