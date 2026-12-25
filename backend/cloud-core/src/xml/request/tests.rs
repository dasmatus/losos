use super::*;

#[test]
fn a_body_of_another_kind_is_refused() {
    let root = Element::new(Namespace::Dav.name("lockinfo"));
    let asked = PropRequest::read(&root).unwrap_err();
    assert_eq!(
        std::string::ToString::to_string(&asked),
        "malformed XML: not a propfind"
    );
    assert!(PropChange::read(&root).is_err());
}

#[test]
fn changes_keep_their_order() {
    let dav = Namespace::Dav;
    let group = |kind: &str, local: &str| {
        let mut prop = Element::new(dav.name("prop"));
        prop.children_mut()
            .push(Element::new(Namespace::Oc.name(local)));
        let mut operation = Element::new(dav.name(kind));
        operation.children_mut().push(prop);
        operation
    };
    let mut root = Element::new(dav.name("propertyupdate"));
    root.set_children(std::vec![
        group("remove", "tags"),
        group("other", "size"),
        group("set", "favorite")
    ]);
    let changes = PropChange::read(&root).unwrap();
    assert_eq!(changes.len(), 2);
    assert_eq!(changes[0], PropChange::Remove(Namespace::Oc.name("tags")));
    assert!(matches!(&changes[1], PropChange::Set(el) if *el.name().local() == "favorite"));
}
