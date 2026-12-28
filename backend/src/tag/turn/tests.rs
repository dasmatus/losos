//! What reaches the mesh's head, a server here, while the box's own model
//! does not answer: nothing listens on its port in a test.

use super::*;
use crate::tag::post_json::fake_http::FakeHttp;
use crate::tag::queue::{take, Fresh, Origin, Post, Record};
use crate::tag::{Assistant, Tag, Visibility};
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
        let gardener = Assistant::build()
            .slug("gardener".into())
            .display("Gardener".into())
            .prompt(String::new())
            .clearance(Visibility::Public)
            .owner("everyone".into())
            .enabled(true)
            .minted(false)
            .mcps(Vec::new())
            .model(String::new())
            .color(String::new())
            .icon(String::new())
            .done();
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
        Runner::default().with_mesh_url(Some(self.head.url()))
    }

    /// Eva's own ask, with what a search found for it.
    fn ask(assistant: &str) -> Job {
        let mut job = Fresh::ask("eva", assistant, Origin::Mention, "What do I owe?");
        job.set_room(Some(Self::room().into()));
        job.set_material(Some(json!({ "hits": [
            { "path": "tax.md", "snippet": ["412 euro"], "source": "cloud" },
            { "path": Self::room(), "snippet": ["a quoted answer"], "source": "chat" },
        ] })));
        job
    }

    /// The ask that the last answer handed to Gardener.
    fn handed_on(&self) -> Job {
        let state = self.tag.state();
        let jobs = state.jobs();
        jobs.iter()
            .find(|job| job.handoffs() == 1)
            .cloned()
            .unwrap()
    }
}

#[test]
fn an_answer_from_graded_material_is_not_asked_of_the_mesh() {
    let garden = Garden::with_head_saying("fine");
    let ask = Garden::ask("tag-losos-tag");
    let prompts = garden
        .tag
        .prompts(&ask, "you are tag", Visibility::Internal);
    assert!(prompts.local().contains("412 euro"));
    let answer = "You owe 412 euro. @gardener can plan around it.";
    garden.tag.answered(&ask, answer, prompts.made_from(false));

    let handed = garden.handed_on();
    assert_eq!(*handed.question(), answer);
    assert_eq!(handed.question_from(), Some(MadeFrom::Guarded));
    assert!(turn(&garden.tag, &garden.runner(), &handed, &|_| {}).is_err());
    assert!(garden.head.is_unused());
}

#[test]
fn an_answer_from_public_data_may_be_handed_on() {
    let garden = Garden::with_head_saying("@gardener knows when to water");
    let mut ask = Fresh::ask("eva", "tag-losos-tag", Origin::Mention, "When?");
    ask.set_room(Some(Garden::room().into()));
    let post: Arc<dyn Post> = Arc::new(Record::default());
    let ask = garden.tag.enqueue(ask).unwrap();
    take(&garden.tag, &post, &garden.runner(), &ask).unwrap();
    assert!(garden.head.next().contains("Question: When?"));

    let handed = garden.handed_on();
    assert_eq!(handed.question_from(), Some(MadeFrom::Public));
    turn(&garden.tag, &garden.runner(), &handed, &|_| {}).unwrap();
    assert!(garden.head.next().contains("knows when to water"));
}
