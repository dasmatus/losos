use super::*;

#[tokio::test]
async fn a_copy_keeps_its_state_with_no_file() {
    let dir = tempdir();
    let store = Arc::new(MemStore::new());
    let h = hub(&store, &dir);
    let key = DocKey::Copy("abc123".into(), 7);
    let doc = h.open(key.clone()).await.unwrap();
    doc.room.replace_text("typed offline\n");
    settle().await;
    drop(doc);
    settle().await;
    let doc = h.open(key).await.unwrap();
    assert_eq!(doc.room.text(), "typed offline\n");
}

#[tokio::test]
async fn a_copy_dropped_before_its_save_stays_gone() {
    let dir = tempdir();
    let hub = hub(&Arc::new(MemStore::new()), &dir);
    let doc = hub.open(DocKey::Copy("s1".into(), 7)).await.unwrap();
    doc.room.replace_text("a recipe that was shared\n");
    hub.save_copy(&doc, &doc.room.encode_state()).unwrap();
    assert_eq!(hub.copies_of("s1"), [7]);
    doc.room
        .replace_text("and taken back while this was typed\n");
    hub.drop_copies("s1");
    settle().await;
    assert_eq!(hub.copies_of("s1"), Vec::<FileId>::new());
}
