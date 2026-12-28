use super::*;

#[test]
fn only_the_five_entities_and_characters_resolve() {
    assert_eq!(Element::entity("amp").as_deref(), Some("&"));
    assert_eq!(Element::entity("#233").as_deref(), Some("é"));
    assert_eq!(Element::entity("#x41").as_deref(), Some("A"));
    assert_eq!(Element::entity("#xD800"), None);
    assert_eq!(Element::entity("nbsp"), None);
}

#[test]
fn the_text_below_comes_in_order_and_trimmed() {
    let mut inner = Element::new(Name::new("DAV:", "b"));
    inner.text = " two ".into();
    let mut outer = Element::new(Name::new("DAV:", "a"));
    outer.text = " one ".into();
    outer.children.push(inner);
    assert_eq!(outer.deep_text(), "one two");
    assert!(outer.find(&[("DAV:", "b")]).is_some());
    assert!(outer.find(&[("DAV:", "b"), ("DAV:", "c")]).is_none());
}
