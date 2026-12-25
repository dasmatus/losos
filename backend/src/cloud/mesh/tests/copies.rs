use super::*;

/// The row goes first and the copies are dropped after it. A document that
/// opens between the two must not outlive the share.
#[tokio::test]
async fn a_copy_opened_while_its_share_is_taken_back_is_dropped() {
    let net = Net::new();
    let (home, store) = net.add("mattbox", vec!["matus"]);
    let (kitchen, _) = net.add("kitchenbox", vec!["eva"]);
    let file = store.add("matus", None, "notes.md", Some(b"x\n"));
    let share = home
        .share(&p("matus"), file, "eva@kitchenbox", Perm::Edit)
        .unwrap();
    eventually("offer", || kitchen.incoming("eva").len() == 1).await;
    kitchen.answer("eva", share.id(), true).await.unwrap();
    let from = kitchen.db.incoming(share.id()).unwrap().into_remote();
    assert!(kitchen.db.remove_incoming(&from, share.id()).unwrap());
    let opened = kitchen.open_kept(share.id(), file).await;
    assert!(matches!(opened, Err(MeshError::NotFound)));
    let key = DocKey::Copy(share.id().clone(), file);
    assert!(kitchen.hub.get(&key).is_none());
    assert_eq!(kitchen.hub.copies_of(share.id()), [0_i64; 0]);
}
