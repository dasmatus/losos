use super::{Links, Package, SharedStrings};

#[test]
fn a_target_stays_under_xl() {
    let member = Package::member;
    assert_eq!(member("worksheets/a.xml").unwrap(), "xl/worksheets/a.xml");
    assert_eq!(
        member("/xl/./worksheets/a.xml").unwrap(),
        "xl/worksheets/a.xml"
    );
    assert_eq!(member("../etc").unwrap_err(), "zip path escapes xl/");
    assert_eq!(member("a\\b").unwrap_err(), "unsafe zip path");
}

#[test]
fn a_member_is_one_sheet_only() {
    let mut links = Links::default();
    for id in ["r0", "r1"] {
        let attributes = [("Id", id), ("Target", "worksheets/a.xml")];
        links
            .add(
                &attributes
                    .map(|(name, value)| (name.into(), value.into()))
                    .into(),
            )
            .unwrap();
    }
    assert_eq!(links.sheet("One", "r0"), Ok("xl/worksheets/a.xml"));
    assert!(links.sheet("Two", "r1").unwrap_err().contains("repeats"));
    assert!(links.sheet("Three", "r2").unwrap_err().contains("no rel"));
}

#[test]
fn a_shared_string_joins_its_runs() {
    let mut strings = SharedStrings::default();
    strings.start("t");
    assert!(!strings.capturing());
    strings.start("si");
    for run in ["Hel", "lo"] {
        strings.start("t");
        strings.text(run);
        strings.end("t", 1).unwrap();
    }
    strings.end("si", 1).unwrap();
    strings.start("si");
    assert!(strings.end("si", 1).is_err());
    assert_eq!(strings.into_list(), ["Hello"]);
}
