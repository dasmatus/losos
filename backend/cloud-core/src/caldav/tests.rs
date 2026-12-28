use super::*;
use crate::xml::{Element, Namespace, PropChange, PropRequest, Response};
use alloc::string::String;
use std::vec;

fn shelf(kind: Kind) -> Shelf<'static> {
    Shelf::build()
        .kind(kind)
        .owner("eva")
        .uri("my cal")
        .name("Work & play")
        .description("")
        .color(Some("#ff0000"))
        .components("VEVENT, VTODO,")
        .timezone(None)
        .position(2)
        .sync(7)
        .done()
}

fn with_text(space: Namespace, local: &str, text: &str) -> Element {
    let mut element = Element::new(space.name(local));
    element.set_text(text.into());
    element
}

fn value(response: &Response, space: Namespace, local: &str) -> String {
    let name = space.name(local);
    let found = response.found().iter().find(|(known, _)| *known == name);
    found.unwrap().1.clone()
}

#[test]
fn a_calendar_says_what_it_is_and_takes() {
    let all = shelf(Kind::Calendar)
        .properties("eva", Rights::Reader)
        .answer(&PropRequest::everything());
    assert_eq!(*all.href(), "/remote.php/dav/calendars/eva/my%20cal/");
    assert_eq!(
        value(&all, Namespace::Dav, "displayname"),
        "Work &amp; play"
    );
    assert_eq!(
        value(&all, Namespace::Caldav, "supported-calendar-component-set"),
        r#"<cal:comp name="VEVENT"/><cal:comp name="VTODO"/>"#
    );
    assert_eq!(
        value(&all, Namespace::Dav, "sync-token"),
        "http://sabre.io/ns/sync/7"
    );
    assert!(!value(&all, Namespace::Dav, "current-user-privilege-set").contains("<d:write/>"));
}

#[test]
fn an_objects_text_comes_only_when_asked_for() {
    let member = Member::build()
        .uri("a.vcf")
        .data("BEGIN:VCARD\nN:<x>")
        .etag("\"1\"")
        .component(None)
        .modified(0)
        .done();
    let shelf = shelf(Kind::AddressBook);
    let all = member.response(&shelf, &PropRequest::everything());
    assert_eq!(all.found().len(), 5);
    let data = Namespace::Carddav.name("address-data");
    let other = Namespace::Caldav.name("calendar-data");
    let asked = member.response(&shelf, &PropRequest::Props(vec![data, other.clone()]));
    assert_eq!(asked.found()[0].1, "BEGIN:VCARD\nN:&lt;x&gt;");
    assert_eq!(*asked.missing(), [other]);
}

#[test]
fn a_multiget_finds_the_names_inside_the_collection() {
    let mut root = Element::new(Namespace::Caldav.name("calendar-multiget"));
    for address in [
        "/remote.php/dav/calendars/eva/my%20cal/a%20b.ics",
        "https://box.local/remote.php/dav/calendars/eva/my%20cal/c.ics",
        "/remote.php/dav/calendars/bob/work/c.ics",
        "https://box.local",
    ] {
        root.children_mut()
            .push(with_text(Namespace::Dav, "href", address));
    }
    assert_eq!(Report::of(&root), Some(Report::Multiget));
    let named: vec::Vec<_> = shelf(Kind::Calendar)
        .named_in(&root)
        .into_iter()
        .map(|(_, uri)| uri)
        .collect();
    assert_eq!(
        named,
        [Some("a b.ics".into()), Some("c.ics".into()), None, None]
    );
}

#[test]
fn a_sync_token_is_one_of_ours_or_unknown() {
    let since = |token: &str| {
        let mut root = Element::new(Namespace::Dav.name("sync-collection"));
        root.children_mut()
            .push(with_text(Namespace::Dav, "sync-token", token));
        Since::read(&root)
    };
    assert_eq!(since(""), Since::Start);
    assert_eq!(since("http://sabre.io/ns/sync/12"), Since::Change(12));
    assert_eq!(since("http://sabre.io/ns/sync/x"), Since::Unknown);
    assert_eq!(since("12"), Since::Unknown);
}

#[test]
fn a_patch_with_one_refused_property_sets_nothing() {
    let name = with_text(Namespace::Dav, "displayname", "Home");
    let odd = Element::new(Namespace::Dav.name("getetag"));
    let patch = Patch::new(vec![
        PropChange::Set(name.clone()),
        PropChange::Set(odd.clone()),
    ]);
    let refusal = patch.refusal("/c/".into()).unwrap();
    assert_eq!(
        *refusal.other(),
        [
            (name.name().clone(), "424 Failed Dependency"),
            (odd.into_name(), "403 Forbidden")
        ]
    );
    let color = Namespace::Apple.name("calendar-color");
    let patch = Patch::new(vec![PropChange::Set(name), PropChange::Remove(color)]);
    assert!(patch.refusal("/c/".into()).is_none());
    assert_eq!(patch.fields().name().as_deref(), Some("Home"));
    assert_eq!(patch.fields().color().as_deref(), Some(""));
    assert_eq!(patch.done("/c/".into()).found().len(), 2);
}

#[test]
fn a_new_collection_is_of_the_kind_its_address_is_for() {
    let mut kind = Element::new(Namespace::Dav.name("resourcetype"));
    kind.children_mut()
        .push(Element::new(Namespace::Caldav.name("calendar")));
    let mut prop = Element::new(Namespace::Dav.name("prop"));
    prop.set_children(vec![kind, with_text(Namespace::Dav, "displayname", "Home")]);
    let mut set = Element::new(Namespace::Dav.name("set"));
    set.children_mut().push(prop);
    let mut root = Element::new(Namespace::Dav.name("mkcol"));
    root.children_mut().push(set);
    let made = Fields::of_new(Kind::Calendar, Some(&root)).unwrap();
    assert_eq!(made.name().as_deref(), Some("Home"));
    assert!(Fields::of_new(Kind::AddressBook, Some(&root)).is_err());
    assert_eq!(
        Fields::of_new(Kind::AddressBook, None),
        Ok(Fields::default())
    );
}

#[test]
fn a_top_list_shows_its_one_entry_when_asked_deep() {
    let person = Person::build()
        .login("eva")
        .name("")
        .email("eva@box.local")
        .done();
    let all = PropRequest::everything();
    assert_eq!(person.top("calendars", &all, false).len(), 1);
    let deep = person.top("principals/users", &all, true);
    assert_eq!(*deep[1].href(), "/remote.php/dav/principals/users/eva/");
    assert_eq!(value(&deep[1], Namespace::Dav, "displayname"), "eva");
    assert!(
        value(&deep[1], Namespace::Caldav, "calendar-user-address-set")
            .starts_with("<d:href>mailto:eva@box.local</d:href><d:href>/remote.php/")
    );
}

#[test]
fn a_token_goes_before_the_end_of_the_answer() {
    let body = Report::document(&[], Some("t&1"));
    assert!(body.ends_with("><d:sync-token>t&amp;1</d:sync-token></d:multistatus>"));
    let conflict = Condition::NoUidConflict(Kind::Calendar, "/a&b".into()).document();
    assert!(conflict.ends_with(
        "><cal:no-uid-conflict><d:href>/a&amp;b</d:href></cal:no-uid-conflict></d:error>"
    ));
}
