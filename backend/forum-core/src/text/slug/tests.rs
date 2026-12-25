use super::*;

#[test]
fn slugs() {
    assert!(Slug::is_ok("a-b-1"));
    assert!(!Slug::is_ok("-a") && !Slug::is_ok("a--b") && !Slug::is_ok("A") && !Slug::is_ok(""));
    assert_eq!(
        Slug::from_title("  Čo je nové? Všetko!  "),
        "co-je-nove-vsetko"
    );
    assert_eq!(Slug::from_title("!!!"), "post");
}

#[test]
fn an_address_is_the_writers_or_the_next_free_one() {
    assert_eq!(Slug::wanted(None), Ok(None));
    assert_eq!(Slug::wanted(Some("")), Ok(None));
    assert_eq!(Slug::wanted(Some("hello")), Ok(Some("hello".into())));
    assert!(matches!(
        Slug::wanted(Some("Bad Slug")),
        Err(Error::Invalid(_))
    ));
    assert_eq!(Slug::numbered("hello", 1), "hello");
    assert_eq!(Slug::numbered("hello", 2), "hello-2");
}
