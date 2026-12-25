use super::*;

fn person(name: &str, admin: bool) -> Person {
    Person::new(name.into(), admin)
}

fn topic(replies: i64, locked: bool, reference: Option<&str>) -> Topic {
    Topic::build()
        .id(1)
        .category("general".into())
        .title("x".into())
        .author("eva".into())
        .created(0)
        .bumped(0)
        .pinned(false)
        .locked(locked)
        .replies(replies)
        .reference(reference.map(Into::into))
        .url(None)
        .done()
}

fn post(remote: Option<&str>) -> Post {
    Post::build()
        .id(1)
        .topic(1)
        .author("eva".into())
        .body("b".into())
        .html("b".into())
        .created(0)
        .edited(None)
        .remote(remote.map(Into::into))
        .done()
}

#[test]
fn a_post_is_its_authors_or_an_administrators() {
    let (eva, jan, admin) = (
        person("eva", false),
        person("jan", false),
        person("matus", true),
    );
    assert_eq!(Rights::edit(&eva, &post(None)), Ok(()));
    assert_eq!(Rights::edit(&admin, &post(None)), Ok(()));
    assert_eq!(Rights::edit(&jan, &post(None)), Err(Error::Forbidden));
    let remote = post(Some("https://social.example/n/1"));
    assert_eq!(Rights::edit(&jan, &remote), Err(Error::Forbidden));
    assert!(matches!(
        Rights::edit(&admin, &remote),
        Err(Error::Invalid(_))
    ));
    assert_eq!(Rights::administer(&eva), Err(Error::Forbidden));
    assert_eq!(Rights::administer(&admin), Ok(()));
}

#[test]
fn a_topic_is_its_authors_until_it_is_answered() {
    let (eva, admin) = (person("eva", false), person("matus", true));
    let (quiet, answered) = (topic(0, false, None), topic(1, false, None));
    assert_eq!(Rights::remove_topic(&eva, &quiet), Ok(()));
    assert_eq!(Rights::remove_topic(&eva, &answered), Err(Error::Forbidden));
    assert_eq!(Rights::remove_topic(&admin, &answered), Ok(()));
    assert_eq!(
        Rights::remove_topic(&person("jan", false), &quiet),
        Err(Error::Forbidden)
    );
}

#[test]
fn locks_channels_and_announcements() {
    let (eva, admin) = (person("eva", false), person("matus", true));
    let locked = topic(0, true, None);
    assert!(matches!(
        Rights::reply(&eva, &locked),
        Err(Error::Invalid(_))
    ));
    assert_eq!(Rights::reply(&admin, &locked), Ok(()));
    assert_eq!(Rights::reply(&eva, &topic(0, false, None)), Ok(()));
    assert!(matches!(
        Rights::start_topic(&eva, "lounge", "channel"),
        Err(Error::Invalid(_))
    ));
    assert_eq!(
        Rights::start_topic(&eva, "announcements", "topics"),
        Err(Error::Forbidden)
    );
    assert_eq!(
        Rights::start_topic(&admin, "announcements", "topics"),
        Ok(())
    );
}

#[test]
fn the_first_post_is_the_topic_except_in_a_channel() {
    let plain = topic(0, false, None);
    assert!(Rights::takes_topic(4, 4, &plain));
    assert!(!Rights::takes_topic(5, 4, &plain));
    let channel = topic(0, false, Some("channel:lounge"));
    assert!(!Rights::takes_topic(4, 4, &channel));
    assert!(Rights::raised(&person("eva", false)).admin());
}
