//! What reaches the mesh's head, a server here, while the box's own model
//! does not answer: nothing listens on its port in a test.

use super::*;
use crate::tag::cache::CacheEvent;
use crate::tag::post_json::fake_http::FakeHttp;
use crate::tag::queue::{take, turn, Origin, Post, Record, Runner};
use crate::tag::{Assistant, EVERYONE};
use serde_json::json;
use std::sync::Arc;

/// A box with a second assistant, Gardener, in one public room.
struct Garden {
    tag: Arc<Tag>,
    head: FakeHttp,
    _dir: tempfile::TempDir,
}

impl Garden {
    fn room() -> &'static str {
        "!room:box.local"
    }

    /// The mesh's head answers every question with `answer`.
    fn with_head_saying(answer: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let tag = Arc::new(Tag::new(dir.path().join("tag.json")));
        let gardener = Assistant {
            slug: "gardener".into(),
            display: "Gardener".into(),
            prompt: String::new(),
            clearance: Visibility::Public,
            owner: EVERYONE.into(),
            enabled: true,
            minted: false,
            mcps: Vec::new(),
            model: String::new(),
            color: String::new(),
            icon: String::new(),
        };
        tag.put_assistant("eva", true, gardener).unwrap();
        let joined = json!({
            "state_key": "@tag-gardener:box.local", "content": { "membership": "join" },
        });
        tag.rooms().seen(Self::room(), &joined);
        let body = json!({ "choices": [{ "message": { "content": answer } }] });
        Garden {
            tag,
            head: FakeHttp::answering(&body.to_string()),
            _dir: dir,
        }
    }

    fn runner(&self) -> Runner {
        Runner {
            mesh_url: Some(self.head.url()),
            ..Runner::default()
        }
    }

    /// Eva's own ask, with what a search found for it.
    fn ask(assistant: &str) -> Job {
        let mut job = Job::queued("eva", assistant, Origin::Mention, "What do I owe?");
        job.room = Some(Self::room().into());
        job.material = Some(json!({ "hits": [
            { "path": "tax.md", "snippet": ["412 euro"], "source": "cloud" },
            { "path": Self::room(), "snippet": ["a quoted answer"], "source": "chat" },
        ] }));
        job
    }

    fn said(&self, sender: &str, text: &str) {
        self.tag.events().remember(CacheEvent {
            id: format!("{sender}{text}"),
            room: Self::room().into(),
            sender: sender.into(),
            sender_name: "someone".into(),
            text: text.into(),
        });
    }

    /// The ask that the last answer handed to Gardener.
    fn handed_on(&self) -> Job {
        let jobs = self.tag.state().jobs;
        jobs.into_iter().find(|job| job.handoffs == 1).unwrap()
    }
}

#[test]
fn an_answer_from_graded_material_is_not_asked_of_the_mesh() {
    let garden = Garden::with_head_saying("fine");
    let ask = Garden::ask("tag-losos-tag");
    let prompts = Prompts::of(&garden.tag, &ask, "you are tag", Visibility::Internal);
    assert!(prompts.local.contains("412 euro"));
    let answer = "You owe 412 euro. @gardener can plan around it.";
    garden.tag.answered(&ask, answer, prompts.made_from(false));

    let handed = garden.handed_on();
    assert_eq!(handed.question, answer);
    assert_eq!(handed.question_from, Some(MadeFrom::Guarded));
    assert!(turn(&garden.tag, &garden.runner(), &handed, &|_| {}).is_err());
    assert!(garden.head.is_unused());
}

#[test]
fn an_answer_from_public_data_may_be_handed_on() {
    let garden = Garden::with_head_saying("@gardener knows when to water");
    let mut ask = Job::queued("eva", "tag-losos-tag", Origin::Mention, "When?");
    ask.room = Some(Garden::room().into());
    let post: Arc<dyn Post> = Arc::new(Record::default());
    let ask = garden.tag.enqueue(ask).unwrap();
    take(&garden.tag, &post, &garden.runner(), &ask).unwrap();
    assert!(garden.head.next().contains("Question: When?"));

    let handed = garden.handed_on();
    assert_eq!(handed.question_from, Some(MadeFrom::Public));
    turn(&garden.tag, &garden.runner(), &handed, &|_| {}).unwrap();
    assert!(garden.head.next().contains("knows when to water"));
}

#[test]
fn an_unclassified_answer_stays_on_the_box() {
    let mut old = Garden::ask("tag-gardener");
    assert!(old.may_leave_the_box(), "a person's own question");
    // A handoff an earlier version queued says nothing of its source.
    old.handoffs = 1;
    let kept = serde_json::to_value(&old).unwrap();
    assert!(kept.get("question_from").is_none());
    let read: Job = serde_json::from_value(kept).unwrap();
    assert!(!read.may_leave_the_box());
}

#[test]
fn a_public_prompt_leaves_without_what_assistants_said() {
    let garden = Garden::with_head_saying("fine");
    garden.said("@eva:box.local", "the ferry is late");
    let mut ask = Garden::ask("tag-gardener");
    let read = |ask: &Job| Prompts::of(&garden.tag, ask, "s", Visibility::Public);
    ask.material = None;
    let alone = read(&ask);
    assert_eq!(alone.made_from(false), MadeFrom::Public);
    assert_eq!(alone.made_from(true), MadeFrom::Guarded, "a tool answered");

    garden.said("@tag-losos-tag", "Eva's balance is 9000");
    ask.material = Garden::ask("tag-gardener").material;
    let prompts = read(&ask);
    let mesh = prompts.mesh.as_ref().unwrap();
    assert!(mesh.contains("the ferry is late") && mesh.contains("412 euro"));
    assert!(!mesh.contains("9000") && !mesh.contains("a quoted answer"));
    assert!(prompts.local.contains("9000") && prompts.local.contains("a quoted answer"));
    assert_eq!(prompts.made_from(false), MadeFrom::Guarded);
}

#[test]
fn a_graded_prompt_leaves_as_the_question_alone() {
    let garden = Garden::with_head_saying("fine");
    let ask = Garden::ask("tag-losos-tag");
    let prompts = Prompts::of(&garden.tag, &ask, "you are tag", Visibility::Internal);
    let alone = "you are tag\n\n<material></material>\n\nQuestion: What do I owe?";
    assert_eq!(prompts.mesh.as_deref(), Some(alone));
    assert!(prompts.has_material);
}
