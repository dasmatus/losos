use super::federation::{remote, signed};
use super::*;
use losos_forum_core::reference::Reference;

/// A Delete for zoe's reply, signed by whoever holds `private` under `key_id`.
async fn forged_delete(r: &Rig, private: &str, key_id: &str, zoe: &str) -> StatusCode {
    let app = app!(r);
    let delete = json!({
        "id": "https://evil.example/d/1",
        "type": "Delete",
        "actor": zoe,
        "object": { "id": "https://social.example/n/7", "type": "Tombstone" },
    });
    let req = signed(private, key_id, "/blog/ana/inbox", &delete).to_request();
    test::call_service(&app, req).await.status()
}

/// zoe's reply under ana's post, as the fediverse would deliver it.
fn with_reply(r: &Rig, zoe: &str) -> String {
    r.forum.store.saw("ana", "Ana").unwrap();
    let (article, _) = r
        .forum
        .store
        .publish(
            &Person {
                name: "ana".into(),
                admin: false,
            },
            None,
            "Out",
            "",
            "Hi",
        )
        .unwrap();
    let reference = Reference::article("ana", &article.slug);
    let who = Person {
        name: "@zoe@social.example".into(),
        admin: false,
    };
    let note = store::Federated {
        note: "https://social.example/n/7",
        actor: zoe,
    };
    r.forum
        .store
        .comment(&who, &reference, "Out", "", "Nice", Some(note))
        .unwrap();
    reference
}

#[actix_web::test]
pub(super) async fn a_key_document_elsewhere_cannot_speak_for_an_actor() {
    let r = rig();
    let (zoe, _) = remote(&r.net);
    let reference = with_reply(&r, &zoe);
    let (public, private) = ap::Keys::make(&mut rand::rng()).unwrap();
    // evil.example serves zoe's actor document with its own key inside.
    let key_id = "https://evil.example/k";
    r.net.docs.lock().unwrap().insert(
        key_id.into(),
        json!({
            "id": zoe,
            "type": "Person",
            "publicKey": { "id": key_id, "owner": zoe, "publicKeyPem": public },
        }),
    );
    assert_eq!(
        forged_delete(&r, &private, key_id, &zoe).await,
        StatusCode::BAD_REQUEST
    );
    // The same key under zoe's own server's name is not zoe's listed key.
    let key_id = format!("{zoe}#other-key");
    assert_eq!(
        forged_delete(&r, &private, &key_id, &zoe).await,
        StatusCode::BAD_REQUEST
    );
    assert!(r.forum.store.topic_by_ref(&reference).unwrap().is_some());
}

#[actix_web::test]
pub(super) async fn another_account_on_the_same_server_cannot_delete_a_reply() {
    let r = rig();
    let (zoe, _) = remote(&r.net);
    let reference = with_reply(&r, &zoe);
    // mallory is a real account on social.example, signing for herself.
    let (public, private) = ap::Keys::make(&mut rand::rng()).unwrap();
    let mallory = "https://social.example/users/mallory".to_string();
    r.net.docs.lock().unwrap().insert(
        mallory.clone(),
        json!({
            "id": mallory,
            "type": "Person",
            "publicKey": { "id": format!("{mallory}#main-key"), "owner": mallory, "publicKeyPem": public },
        }),
    );
    let status = forged_delete(&r, &private, &format!("{mallory}#main-key"), &mallory).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    assert!(r.forum.store.topic_by_ref(&reference).unwrap().is_some());
}
