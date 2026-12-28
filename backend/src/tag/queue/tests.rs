use super::*;
use crate::tag::turn::turn_result;
use serde_json::json;

use crate::tag::Tag;

mod answers;
mod scheduling;

fn tag() -> Arc<Tag> {
    let dir = std::env::temp_dir().join(format!(
        "losos-queue-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or_default(|d| d.subsec_nanos().to_string())
    ));
    Arc::new(Tag::new(dir.join("tag.json")))
}

#[test]
fn one_run_writes_its_answer_into_the_file() {
    let tag = tag();
    let job = tag
        .enqueue(
            Fresh::ask("eva", "tag-losos-tag", Origin::Mention, "What is due?")
                .with_material(Some(json!([{ "path": "a.md", "snippet": ["", "tax"] }]))),
        )
        .unwrap();
    let post: Arc<dyn Post> = Arc::new(Record::default());
    let config = Runner::default();
    // No model, no harness: the ask's own turn is the box's refusal,
    // persisted as the job's error.
    take(&tag, &post, &config, &job).unwrap_err();
    let state = tag.state();
    let done = state.jobs().iter().find(|j| j.id() == job.id()).unwrap();
    assert_eq!(done.state(), losos_states::State::Failed);
    assert!(done.error().is_some());
}

/// A [`Post`] that keeps every line the room would have seen, in order.
#[derive(Default)]
struct Trace(std::sync::Mutex<Vec<String>>);

impl Trace {
    fn push(&self, line: String) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(line);
    }
}

mod basics;
