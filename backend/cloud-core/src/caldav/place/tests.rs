use super::*;

#[test]
fn dav_addresses_route_to_the_right_place() {
    let route = |path: &str| Place::route(path).map(Result::ok);
    assert_eq!(
        route("/remote.php/dav/principals/users/eva/"),
        Some(Some(Place::Principal("eva".into())))
    );
    assert_eq!(
        route("/remote.php/dav/calendars/eva/personal/a%20b.ics"),
        Some(Some(Place::Object(
            Kind::Calendar,
            "eva".into(),
            "personal".into(),
            "a b.ics".into()
        )))
    );
    assert_eq!(
        route("/remote.php/dav/addressbooks/users/eva/contacts/"),
        Some(Some(Place::Collection(
            Kind::AddressBook,
            "eva".into(),
            "contacts".into()
        )))
    );
    assert_eq!(route("/remote.php/dav/files/eva/x"), None);
    assert_eq!(route("/remote.php/dav/calendars/eva/a/b/c"), Some(None));
    assert_eq!(route("/remote.php/dav/addressbooks/eva"), Some(None));
    assert_eq!(route("/remote.php/dav/principals/groups/a"), Some(None));
    assert_eq!(
        route("/remote.php/dav/calendars/"),
        Some(Some(Place::Top("calendars")))
    );
}
