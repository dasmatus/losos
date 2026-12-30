//! Only the box recorded as a person's home may move their head or send
//! their objects; any other paired box is ignored.

use losos_hivemind::ObjectId;
use losos_hivemind_server::frames::Frame;
use losos_hivemind_server::index::{Index, Role};
use losos_hivemind_server::serve::Boxes;
use losos_hivemind_server::words::Words;

#[tokio::test]
async fn another_box_cannot_take_over_a_person() {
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
    let head = |bytes: Vec<u8>| Frame::Head {
        person: person.clone(),
        head: bytes,
    };
    boxes
        .handle("home.local", head(vec![1]))
        .await
        .expect("home");
    boxes
        .handle("evil.local", head(vec![9]))
        .await
        .expect("evil");
    assert_eq!(
        index.person(&person).await.expect("p"),
        Some((Role::Candidate, vec![1]))
    );
    assert_eq!(
        index.home_of(&person).await.expect("home").as_deref(),
        Some("home.local")
    );

    let planted = Frame::Objects {
        person: person.clone(),
        objects: vec![(ObjectId::new([7; 32]), vec![0; 10])],
    };
    boxes.handle("evil.local", planted).await.expect("planted");
    assert!(!dir.path().join("objects").join(&person).exists());

    boxes
        .handle("home.local", head(vec![2]))
        .await
        .expect("moved");
    assert_eq!(
        index.person(&person).await.expect("p"),
        Some((Role::Candidate, vec![2]))
    );
}
