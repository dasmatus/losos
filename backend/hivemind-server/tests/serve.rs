//! A candidate keeps what the home box sends and drops it only when the
//! home box says so.

use losos_hivemind::ObjectId;
use losos_hivemind_server::frames::Frame;
use losos_hivemind_server::index::{Index, Role};
use losos_hivemind_server::serve::Boxes;
use losos_hivemind_server::words::Words;

#[tokio::test]
async fn only_the_home_box_can_make_a_candidate_drop_a_person() {
    let dir = tempfile::tempdir().expect("dir");
    let index = Index::open(&dir.path().join("index.db"))
        .await
        .expect("index");
    let words = Words::default();
    let boxes = Boxes::build()
        .root(dir.path().join("objects"))
        .index(&index)
        .standby(true)
        .words(&words)
        .done();
    let person = "ab12".to_string();
    let head = Frame::Head {
        person: person.clone(),
        head: vec![1, 2, 3],
    };
    boxes.handle("home.local", head).await.expect("head");
    let objects = vec![(ObjectId::new([7; 32]), vec![9; 100])];
    boxes
        .handle(
            "home.local",
            Frame::Objects {
                person: person.clone(),
                objects,
            },
        )
        .await
        .expect("objects");
    assert_eq!(
        index.person(&person).await.expect("p"),
        Some((Role::Candidate, vec![1, 2, 3]))
    );

    let want = Frame::Want {
        person: person.clone(),
        ids: vec![ObjectId::new([7; 32])],
    };
    let answer = boxes.handle("home.local", want).await.expect("want");
    assert_eq!(
        answer,
        vec![
            Frame::Objects {
                person: person.clone(),
                objects: vec![(ObjectId::new([7; 32]), vec![9; 100])]
            },
            Frame::Objects {
                person: person.clone(),
                objects: Vec::new()
            }
        ]
    );

    boxes
        .handle(
            "other.local",
            Frame::Drop {
                person: person.clone(),
            },
        )
        .await
        .expect("drop");
    assert!(dir.path().join("objects").join(&person).exists());
    boxes
        .handle(
            "home.local",
            Frame::Drop {
                person: person.clone(),
            },
        )
        .await
        .expect("drop");
    assert!(!dir.path().join("objects").join(&person).exists());
    assert_eq!(index.person(&person).await.expect("p"), None);
}

#[tokio::test]
async fn a_box_that_does_not_share_its_storage_takes_nothing_in() {
    let dir = tempfile::tempdir().expect("dir");
    let index = Index::open(&dir.path().join("index.db"))
        .await
        .expect("index");
    let words = Words::default();
    let boxes = Boxes::build()
        .root(dir.path().join("objects"))
        .index(&index)
        .standby(false)
        .words(&words)
        .done();
    let person = "ab12".to_string();
    let head = Frame::Head {
        person: person.clone(),
        head: vec![1, 2, 3],
    };
    boxes.handle("home.local", head).await.expect("head");
    let objects = vec![(ObjectId::new([7; 32]), vec![9; 100])];
    let sent = Frame::Objects {
        person: person.clone(),
        objects,
    };
    boxes.handle("home.local", sent).await.expect("objects");
    assert_eq!(index.person(&person).await.expect("p"), None);
    assert!(!dir.path().join("objects").join(&person).exists());
}
