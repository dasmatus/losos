use super::{json, Actor};
use crate::{
    activitypub::{Incoming, Remote, Reply},
    error::Error,
};
use serde_json::Value;

fn read(activity: &Value) -> Incoming {
    let me = Actor {
        origin: "https://box.example",
        name: "eva",
    };
    Incoming::read(&me, activity, &zoe()).unwrap()
}

fn zoe() -> Value {
    json!({
        "id": "https://social.example/users/zoe",
        "preferredUsername": "zoe",
        "inbox": "https://social.example/users/zoe/inbox",
    })
}

#[test]
fn only_a_follow_of_this_blog_is_one() {
    let follow = |whom: &str| json!({ "type": "Follow", "object": whom });
    assert_eq!(
        read(&follow("https://box.example/blog/eva")),
        Incoming::Follow {
            inbox: "https://social.example/users/zoe/inbox".into()
        }
    );
    assert_eq!(
        read(&follow("https://box.example/blog/jan")),
        Incoming::Nothing
    );
    assert_eq!(
        read(&json!({ "type": "Undo", "object": { "type": "Follow" } })),
        Incoming::Unfollow
    );
    assert_eq!(
        read(&json!({ "type": "Undo", "object": { "type": "Like" } })),
        Incoming::Nothing
    );
}

#[test]
fn a_reply_names_the_post_and_its_own_writer() {
    let mut create = json!({
        "type": "Create",
        "actor": "https://social.example/users/zoe",
        "object": {
            "id": "https://social.example/n/7",
            "attributedTo": "https://social.example/users/zoe",
            "inReplyTo": "https://box.example/blog/eva/hello",
            "content": "<p>Nice</p>",
        },
    });
    assert_eq!(
        read(&create),
        Incoming::Reply {
            slug: "hello".into()
        }
    );
    let actor = zoe();
    assert_eq!(Incoming::from_signer(&create, &actor), Ok(()));
    let reply = Reply::read(&create, &actor).unwrap();
    assert_eq!(reply.who.name, "@zoe@social.example");
    assert_eq!(reply.text, "Nice");
    assert_eq!(reply.note.note, "https://social.example/n/7");
    create["object"]["attributedTo"] = json!("https://social.example/users/eve");
    assert!(Reply::read(&create, &actor).is_err());
    create["object"]["inReplyTo"] = json!("https://box.example/blog/jan/hello");
    assert_eq!(read(&create), Incoming::Nothing);
    create["actor"] = json!("https://social.example/users/eve");
    assert!(Incoming::from_signer(&create, &actor).is_err());
}

#[test]
fn a_delete_names_its_note_either_way() {
    let gone = Incoming::Delete {
        note: "https://social.example/n/7".into(),
    };
    let note = "https://social.example/n/7";
    assert_eq!(
        read(&json!({ "type": "Delete", "object": { "id": note } })),
        gone
    );
    assert_eq!(read(&json!({ "type": "Delete", "object": note })), gone);
}

#[test]
fn a_body_that_is_not_json_is_refused() {
    let activity = Incoming::parse(br#"{"type":"Follow"}"#).unwrap();
    assert_eq!(activity["type"], "Follow");
    assert_eq!(
        Incoming::parse(b"{"),
        Err(Error::Invalid("not JSON".into()))
    );
    assert_eq!(Remote::id_of(&zoe()), "https://social.example/users/zoe");
    assert_eq!(Remote::id_of(&activity), "");
}
