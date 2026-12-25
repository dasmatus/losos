//! The index answers every task of the service, many at the same moment.

use std::sync::Arc;

use losos_hivemind_server::index::{Index, Role};
use losos_hivemind_server::peers::Peer;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn tasks_that_ask_at_the_same_moment_all_get_an_answer() {
    let dir = tempfile::tempdir().expect("dir");
    let index = Index::open(&dir.path().join("index.db")).await;
    let index = Arc::new(index.expect("index"));
    let peer = Peer::build()
        .name("b.local".to_string())
        .public(vec![1; 32])
        .url("ws://b.local:2334".to_string())
        .done();
    index.pair(&peer).await.expect("paired");
    let tasks: Vec<_> = (0..8)
        .map(|task| {
            let index = index.clone();
            tokio::spawn(async move {
                let person = format!("person-{task}");
                for turn in 0..50_u8 {
                    let head = [turn];
                    let kept = index.set_person(&person, Role::Shared, &head).await;
                    kept.expect("a write");
                    assert_eq!(index.peers().await.expect("a list").len(), 1);
                    let here = index.person(&person).await.expect("a read");
                    assert_eq!(here, Some((Role::Shared, head.to_vec())));
                }
            })
        })
        .collect();
    for task in tasks {
        task.await.expect("every query answered");
    }
}
