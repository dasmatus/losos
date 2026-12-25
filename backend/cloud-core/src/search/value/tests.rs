use super::*;

#[test]
fn a_word_is_read_as_its_property_wants_it() {
    let date = Namespace::Dav.name("getlastmodified");
    let http = |text: &str| (text == "Sun, 06 Nov 1994 08:49:37 GMT").then_some(784_111_777);
    let read = |name: &Name, text: &str| Value::literal(name, text, http);
    let moment = Value::Num(784_111_777.0);
    assert_eq!(read(&date, "784111777"), moment);
    assert_eq!(read(&date, "Sun, 06 Nov 1994 08:49:37 GMT"), moment);
    assert_eq!(read(&date, "1994-11-06T08:49:37Z"), moment);
    assert_eq!(read(&date, "1900-01-01T00:00:00Z"), Value::Num(0.0));
    assert_eq!(read(&date, "soon"), Value::Text("soon".into()));
    let name = Namespace::Dav.name("displayname");
    assert_eq!(read(&name, "2026"), Value::Text("2026".into()));
    let size = Namespace::Oc.name("size");
    assert_eq!(read(&size, "2026"), Value::Num(2026.0));
}
