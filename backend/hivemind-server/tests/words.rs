//! What one box says about a topic reaches the boxes paired with it, and
//! no other.

pub mod common;

use common::Running;

#[tokio::test]
async fn a_word_is_heard_from_the_box_that_said_it() {
    let dir = tempfile::tempdir().expect("dir");
    let alpha = Running::start(dir.path(), "alpha.local").await;
    let beta = Running::start(dir.path(), "beta.local").await;
    let gamma = Running::start(dir.path(), "gamma.local").await;
    assert_eq!(alpha.pair(&beta).await, "ok\talpha.local");
    assert_eq!(beta.pair(&gamma).await, "ok\tbeta.local");

    assert_eq!(alpha.ask("hear\tab12").await, "ok");
    assert!(!alpha.objects().exists(), "a word is no object");
    assert_eq!(beta.ask("say\tab12\tbeef").await, "ok");
    assert_eq!(gamma.ask("say\tab12\tcafe").await, "ok");
    // gamma is paired with beta alone, so alpha never hears it.
    assert_eq!(alpha.ask("hear\tab12").await, "ok\tbeta.local\tbeef");
    assert_eq!(
        beta.ask("hear\tab12").await,
        "ok\tgamma.local\tcafe",
        "alpha has said nothing"
    );
    assert_eq!(alpha.ask("hear\tcd34").await, "ok", "another topic");

    // Taken back, and too long to say at all.
    assert_eq!(beta.ask("say\tab12\t").await, "ok");
    assert_eq!(alpha.ask("hear\tab12").await, "ok");
    let long = "00".repeat(64 * 1024 + 1);
    assert!(beta
        .ask(&format!("say\tab12\t{long}"))
        .await
        .starts_with("error"));
}
