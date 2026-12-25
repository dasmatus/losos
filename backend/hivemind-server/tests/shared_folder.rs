//! A folder every paired box holds and writes, as lososd's mesh sync uses
//! it: each box writes its own place, a gather brings the others' writes
//! in, and an unpaired box gets nothing.

mod common;
use common::Running;

struct Folder;

impl Folder {
    fn key() -> String {
        "0a".repeat(32)
    }

    fn share() -> String {
        format!("share\tf00d\t{}", Self::key())
    }

    fn line(command: &str, rest: &str) -> String {
        format!("{command}\tf00d\t{}\t{rest}", Self::key())
    }

    fn hex(text: &str) -> String {
        losos_hivemind_server::hex::Hex::encode(text.as_bytes())
    }
}

#[tokio::test]
async fn paired_boxes_gather_each_others_writes() {
    let dir = tempfile::tempdir().expect("dir");
    let alpha = Running::start(dir.path(), "alpha.local").await;
    let beta = Running::start(dir.path(), "beta.local").await;
    let stranger = Running::start(dir.path(), "stranger.local").await;
    assert_eq!(alpha.pair(&beta).await, "ok\talpha.local");

    let boxes = [(&alpha, "alpha"), (&beta, "beta"), (&stranger, "stranger")];
    for (node, _) in boxes {
        let share = node.ask(&Folder::share()).await;
        assert!(share.starts_with("ok\t"), "{share}");
    }
    // Written apart, before any box has heard of the others' writes.
    for (node, name) in boxes {
        let body = format!("{name}/a.nix\t{}", Folder::hex(name));
        let wrote = node.ask(&Folder::line("write", &body)).await;
        assert!(wrote.starts_with("ok\t"), "{wrote}");
    }
    // alpha merges beta's write; beta then takes the merge as it is.
    let merged = alpha.ask(&Folder::share()).await;
    assert_eq!(beta.ask(&Folder::share()).await, merged);
    for node in [&alpha, &beta] {
        assert_eq!(node.ask(&Folder::line("list", "/")).await, "ok\talpha,beta");
        let read = node.ask(&Folder::line("read", "beta/a.nix")).await;
        assert_eq!(read, format!("ok\t{}", Folder::hex("beta")));
        assert!(node.objects().join("f00d").is_dir());
    }
    // The unpaired box keeps only its own, and nobody gets its write.
    assert_eq!(
        stranger.ask(&Folder::line("list", "/")).await,
        "ok\tstranger"
    );
    let missing = alpha.ask(&Folder::line("read", "stranger/a.nix")).await;
    assert!(missing.starts_with("error\t"), "{missing}");
}
