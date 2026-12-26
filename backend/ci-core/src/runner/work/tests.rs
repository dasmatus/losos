use super::*;
use serde_json::json;

#[test]
fn chunks_end_between_characters() {
    let mut log = "\u{e9}".repeat(Chunk::largest());
    let first = Chunk::take(&mut log);
    assert!(first.len() <= Chunk::largest());
    assert_eq!(
        first.len() + Chunk::take(&mut log).len(),
        Chunk::largest() * 2
    );
    let mut log = alloc::format!("a{}", "\u{e9}".repeat(Chunk::largest()));
    assert_eq!(Chunk::take(&mut log).len(), Chunk::largest() - 1);
}

#[test]
fn a_job_names_its_image_or_gets_the_box_s() {
    let by_label = [(
        "ubuntu-latest".to_string(),
        "docker.io/library/ubuntu:24.04".to_string(),
    )]
    .into_iter()
    .collect();
    let images = Images {
        by_label: &by_label,
        default: "losos-ci-base",
    };
    assert_eq!(
        images.of(&json!({ "runsOn": ["ubuntu-latest"] })),
        "docker.io/library/ubuntu:24.04"
    );
    assert_eq!(
        images.of(&json!({ "runsOn": ["self-hosted"] })),
        "losos-ci-base"
    );
    assert_eq!(
        images.of(&json!({ "container": "node:20", "runsOn": [] })),
        "node:20"
    );
    assert_eq!(
        images.of(&json!({ "container": { "image": "x:1" } })),
        "x:1"
    );
}

#[test]
fn a_claim_s_answer_becomes_work() {
    let work = Work::read(&json!({
        "kind": "mesh", "id": "a/b.1", "name": "CI / test", "timeoutSecs": 5, "archive": "aGk=",
    }))
    .unwrap();
    assert_eq!(work.folder(), "mesh-a_b_1");
    assert_eq!(work.timeout, Duration::from_mins(1));
    assert_eq!(work.archive, b"hi");
    assert_eq!(work.origin, "");
    assert!(Work::read(&json!({ "archive": "no!" })).is_err());
}
