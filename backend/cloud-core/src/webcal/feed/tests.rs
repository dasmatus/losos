use super::*;

#[test]
fn addresses_are_kept_as_given_without_secrets() {
    assert_eq!(
        Feed::normalize(" webcal://feeds.example/tax.ics ").unwrap(),
        "webcal://feeds.example/tax.ics"
    );
    assert_eq!(
        Feed::normalize("https://x.edupage.org/timetable/ics?id=1&k=a b").unwrap(),
        "https://x.edupage.org/timetable/ics?id=1&k=a%20b"
    );
    assert!(Feed::normalize("ftp://feeds.example/a.ics").is_err());
    assert!(Feed::normalize("file:///etc/passwd").is_err());
    assert!(Feed::normalize("https://me:secret@feeds.example/a.ics").is_err());
    assert!(Feed::normalize("https://").is_err());
    assert_eq!(
        Feed::attempts("webcal://feeds.example/a.ics"),
        ["https://feeds.example/a.ics", "http://feeds.example/a.ics"]
    );
    assert_eq!(
        Feed::attempts("webcals://f.example/a"),
        ["https://f.example/a"]
    );
    assert_eq!(Feed::attempts("http://f.example/a"), ["http://f.example/a"]);
}
