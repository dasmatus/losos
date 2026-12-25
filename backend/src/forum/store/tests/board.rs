use super::*;
use losos_forum_core::records::Post;

#[test]
pub(super) fn a_new_forum_has_its_boards_and_a_channel() {
    let s = Store::memory().unwrap();
    let slugs: Vec<_> = s
        .categories()
        .unwrap()
        .into_iter()
        .map(|c| (c.slug().clone(), c.kind().clone()))
        .collect();
    assert_eq!(
        slugs,
        [
            ("general".to_string(), "topics".to_string()),
            ("announcements".into(), "topics".into()),
            ("lounge".into(), "channel".into()),
            ("blog-comments".into(), "topics".into()),
        ]
    );
}

#[test]
pub(super) fn a_reply_bumps_its_topic_and_counts() {
    let s = Store::memory().unwrap();
    let a = s
        .start_topic(&eva(), "general", "First", "Hello **there**")
        .unwrap();
    let b = s.start_topic(&eva(), "general", "Second", "Hi").unwrap();
    assert_eq!(s.topics("general", 0).unwrap()[0].id(), b.id());
    s.db().execute("UPDATE topics SET bumped = 0", []).unwrap();
    s.reply(&owner(), a.id(), "Answer").unwrap();
    let list = s.topics("general", 0).unwrap();
    assert_eq!(list[0].id(), a.id());
    assert_eq!(list[0].replies(), 1);
    let posts = s.posts(a.id(), 0).unwrap();
    assert!(
        posts[0].html().contains("<strong>there</strong>"),
        "{}",
        posts[0].html()
    );
    let general = s.category("general").unwrap();
    assert_eq!((general.topics(), general.posts()), (2, 3));
    assert_eq!(*general.last().clone().unwrap().author(), "matus");
}

#[test]
pub(super) fn markup_is_sanitized() {
    let s = Store::memory().unwrap();
    let t = s
        .start_topic(
            &eva(),
            "general",
            "x",
            "<script>alert(1)</script><img src=x onerror=alert(1)>",
        )
        .unwrap();
    let html = s.posts(t.id(), 0).unwrap()[0].html().clone();
    assert!(!html.contains("<script"), "{html}");
    assert!(!html.contains("onerror"), "{html}");
}

#[test]
pub(super) fn only_the_author_or_an_admin_changes_a_post() {
    let s = Store::memory().unwrap();
    let t = s.start_topic(&eva(), "general", "x", "mine").unwrap();
    let p = s.posts(t.id(), 0).unwrap()[0].id();
    let other = Person::build().name("jan".into()).admin(false).done();
    assert_eq!(s.edit(&other, p, "theirs"), Err(Error::Forbidden));
    assert!(s.edit(&eva(), p, "still mine").unwrap().edited().is_some());
    assert_eq!(s.delete_topic(&other, t.id()), Err(Error::Forbidden));
    s.reply(&other, t.id(), "answer").unwrap();
    // Answered: the author can no longer take the whole thread away.
    assert_eq!(s.delete_topic(&eva(), t.id()), Err(Error::Forbidden));
    assert_eq!(s.delete_topic(&owner(), t.id()).unwrap(), "general");
    assert_eq!(s.topic(t.id()), Err(Error::NotFound));
}

#[test]
pub(super) fn locked_topics_and_announcements() {
    let s = Store::memory().unwrap();
    assert_eq!(
        s.start_topic(&eva(), "announcements", "x", "y"),
        Err(Error::Forbidden)
    );
    let t = s
        .start_topic(&owner(), "announcements", "News", "y")
        .unwrap();
    assert_eq!(
        s.moderate(&eva(), t.id(), Some(true), None),
        Err(Error::Forbidden)
    );
    let t = s
        .moderate(&owner(), t.id(), Some(true), Some(true))
        .unwrap();
    assert!(t.pinned() && t.locked());
    assert!(matches!(
        s.reply(&eva(), t.id(), "no"),
        Err(Error::Invalid(_))
    ));
    s.reply(&owner(), t.id(), "still can").unwrap();
}

#[test]
pub(super) fn a_channel_keeps_its_messages_in_order() {
    let s = Store::memory().unwrap();
    assert!(matches!(
        s.start_topic(&eva(), "lounge", "x", "y"),
        Err(Error::Invalid(_))
    ));
    let a = s.say(&eva(), "lounge", "one").unwrap();
    let b = s.say(&owner(), "lounge", "two").unwrap();
    let all = s.messages("lounge", None, 50).unwrap();
    assert_eq!(
        all.iter().map(Post::id).collect::<Vec<_>>(),
        [a.id(), b.id()]
    );
    assert_eq!(
        s.messages("lounge", Some(a.id()), 50).unwrap()[0].id(),
        b.id()
    );
    // Removing the first message keeps the channel.
    s.delete_post(&eva(), a.id()).unwrap();
    assert_eq!(s.messages("lounge", None, 50).unwrap().len(), 1);
    assert!(
        s.latest(0).unwrap().is_empty(),
        "channels are not in Latest"
    );
}
