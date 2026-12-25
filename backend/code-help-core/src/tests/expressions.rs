use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use losos_editor_core::Language;

use crate::Expression;

struct Asked;

impl Asked {
    fn names(text: &str, reading: &str, items: Option<&str>) -> Vec<String> {
        let at = text.find('|').expect("a cursor");
        let asked = Expression::new(
            text.replacen('|', "", 1),
            reading.into(),
            items.map(Into::into),
        );
        let offers = asked.offers(at);
        let offers = offers.iter().flat_map(|offers| offers.offers().iter());
        offers.map(|offer| offer.name().clone()).collect()
    }

    fn flaws(text: &str, items: Option<&str>) -> Vec<(String, String)> {
        let asked = Expression::new(text.into(), "apps.list".into(), items.map(Into::into));
        let flaws = asked.flaws().into_iter();
        let flaws = flaws.map(|flaw| {
            let says = flaw.says().trim_start_matches("codeHelp.flaw.");
            (text[flaw.range().clone()].to_string(), says.to_string())
        });
        flaws.collect()
    }
}

#[test]
fn only_what_the_expression_can_name_is_offered() {
    let names = Asked::names("|", "storage.bytes", None);
    assert_eq!(names, ["m", "stat", "fmt", "true", "false", "null"]);
    let item = Asked::names("|", "apps.list", Some("m.apps"));
    assert!(item.contains(&"it".to_string()));
}

#[test]
fn a_reading_has_its_own_members() {
    let names = Asked::names("m.totalBytes - m.|", "storage.bytes", None);
    assert!(names.contains(&"usedBytes".to_string()));
    let names = Asked::names("m.|", "apps.list", None);
    assert_eq!(names, ["apps", "hostName"]);
    assert_eq!(Asked::names("m.apps.|", "apps.list", None), ["length"]);
    assert!(Asked::names("stat.|", "apps.list", None).contains(&"median".to_string()));
}

#[test]
fn an_item_is_one_of_the_list() {
    let names = Asked::names("it.|", "apps.list", Some("m.apps"));
    assert_eq!(names, ["id", "name", "path", "reachable", "onMesh"]);
    assert_eq!(Asked::names("it.|", "apps.list", Some("m.")), [""; 0]);
}

#[test]
fn a_call_names_its_argument() {
    let text = "fmt.bytes(m.x, ";
    let asked = Expression::new(text.into(), "storage.bytes".into(), None);
    let call = asked.call(text.len()).expect("a call");
    assert_eq!((call.name().as_str(), call.argument()), ("bytes", 1));
    assert_eq!(call.about().as_deref(), Some("codeHelp.Fmt.bytes"));
}

#[test]
fn names_there_are_none_of_are_marked() {
    let of = |word: &str, flaw: &str| [(word.to_string(), flaw.to_string())];
    assert_eq!(
        Asked::flaws("m.apps.length > 2 ? \"many\" : null", None),
        []
    );
    assert_eq!(Asked::flaws("m.aps", None), of("aps", "member"));
    assert_eq!(Asked::flaws("m.apps.size", None), of("size", "member"));
    assert_eq!(Asked::flaws("Math.round(1)", None), of("Math", "name"));
    assert_eq!(Asked::flaws("it.name", None), of("it", "name"));
    assert_eq!(Asked::flaws("it.name", Some("m.apps")), []);
    assert_eq!(
        Asked::flaws("stat.average([1, 2])", None),
        of("average", "member")
    );
}
