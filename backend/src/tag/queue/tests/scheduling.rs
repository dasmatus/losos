use super::*;

#[test]
fn a_paused_suggestion_and_a_running_mention() {
    assert!(constrain_idle(&tag_for_pressure(), true));
}

fn tag_for_pressure() -> Arc<Tag> {
    let dir = std::env::temp_dir().join(format!("losos-queue-p-{}", std::process::id()));
    Arc::new(Tag::new(dir.join("tag.json")))
}
