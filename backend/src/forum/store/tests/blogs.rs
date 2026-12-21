use super::*;

#[test]
pub(super) fn comments_open_one_topic_per_reference() {
    let s = Store::memory().unwrap();
    let (t, first) = s
        .comment(
            &eva(),
            "blog:matus/hello",
            "Hello",
            "https://box/blog/matus/hello",
            "Nice",
            None,
        )
        .unwrap();
    assert_eq!(t.category, Builtin::BlogComments.slug());
    let (t2, second) = s
        .comment(&owner(), "blog:matus/hello", "ignored", "", "Thanks", None)
        .unwrap();
    assert_eq!(t.id, t2.id);
    assert_ne!(first.id, second.id);
    assert_eq!(t2.url.as_deref(), Some("https://box/blog/matus/hello"));
    // A reply from another server arrives once, however often it is sent.
    let remote = Person {
        name: "@ana@social.example".into(),
        admin: false,
    };
    let (_, r1) = s
        .comment(&remote, "blog:matus/hello", "", "", "Hi", Some(ana_note()))
        .unwrap();
    let (_, r2) = s
        .comment(&remote, "blog:matus/hello", "", "", "Hi", Some(ana_note()))
        .unwrap();
    assert_eq!(r1.id, r2.id);
    // Only the actor whose signature brought the note may delete it, not
    // another account on the same server.
    s.delete_remote(ana_note().note, "https://social.example/users/mallory")
        .unwrap();
    assert!(s.post(r1.id).is_ok());
    s.delete_remote(ana_note().note, ana_note().actor).unwrap();
    assert!(s.post(r1.id).is_err());
}

#[test]
pub(super) fn publishing_picks_a_free_address_and_rewrites_in_place() {
    let s = Store::memory().unwrap();
    let (a, fresh) = s
        .publish(&eva(), None, "Hello, světe!", "", "# Hi")
        .unwrap();
    assert!(fresh);
    assert_eq!(a.slug, "hello-svete");
    let (b, _) = s.publish(&eva(), None, "Hello světe", "", "again").unwrap();
    assert_eq!(b.slug, "hello-svete-2");
    let (c, fresh) = s
        .publish(&eva(), Some("hello-svete"), "Hello", "short", "changed")
        .unwrap();
    assert!(!fresh);
    assert_eq!((c.id, c.summary.as_str()), (a.id, "short"));
    assert!(c.updated.is_some());
    assert_eq!(s.article_count("eva").unwrap(), 2);
    assert!(matches!(
        s.publish(&eva(), Some("Bad Slug"), "x", "", "y"),
        Err(Error::Invalid(_))
    ));
    assert_eq!(
        s.unpublish(&owner(), "eva", "hello-svete-2").unwrap().id,
        b.id
    );
    assert_eq!(s.bloggers().unwrap()[0].0, "eva");
}

#[test]
pub(super) fn deliveries_back_off_and_give_up() {
    let s = Store::memory().unwrap();
    s.queue(
        "eva",
        &[
            "https://a/inbox".into(),
            "https://a/inbox".into(),
            "https://b/inbox".into(),
        ],
        "{}",
    )
    .unwrap();
    let due = s.due(10).unwrap();
    assert_eq!(due.len(), 2, "one per inbox");
    s.retry(due[0].id, 0).unwrap();
    assert_eq!(s.due(10).unwrap().len(), 1);
    s.retry(due[1].id, 12).unwrap();
    assert_eq!(s.due(10).unwrap(), [] as [crate::forum::store::Delivery; 0]);
}

#[test]
pub(super) fn slugs() {
    assert!(Text::slug_ok("a-b-1"));
    assert!(
        !Text::slug_ok("-a") && !Text::slug_ok("a--b") && !Text::slug_ok("A") && !Text::slug_ok("")
    );
    assert_eq!(
        Text::slugify("  Čo je nové? Všetko!  "),
        "co-je-nove-vsetko"
    );
    assert_eq!(Text::slugify("!!!"), "post");
}

#[test]
pub(super) fn keys_are_made_once() {
    let s = Store::memory().unwrap();
    assert_eq!(
        s.keys("eva", || Ok(("p".into(), "k".into()))),
        Err(Error::NotFound)
    );
    s.saw("eva", "Eva").unwrap();
    assert_eq!(
        s.keys("eva", || Ok(("p".into(), "k".into()))).unwrap().0,
        "p"
    );
    assert_eq!(
        s.keys("eva", || Ok(("q".into(), "l".into()))).unwrap().0,
        "p"
    );
    assert_eq!(s.display("eva").unwrap(), "Eva");
    assert_eq!(s.display("nobody").unwrap(), "nobody");
}
