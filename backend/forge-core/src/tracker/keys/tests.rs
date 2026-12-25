use super::*;

#[test]
fn keys_come_from_names() {
    assert_eq!(Keys::for_name("losos"), "LOS");
    assert_eq!(Keys::for_name("losos-config"), "LC");
    assert_eq!(Keys::for_name("Backup scripts for the box"), "BSFT");
    assert_eq!(Keys::for_name("myProject"), "MP");
    assert_eq!(Keys::for_name("x"), "XX");
    assert_eq!(Keys::for_name("42"), "ISS");
    assert_eq!(Keys::for_name("Zahrada"), "ZAH");
}

#[test]
fn keys_parse() {
    assert_eq!(Keys::parse("LOS-12"), Some(("LOS".into(), 12)));
    assert_eq!(Keys::parse("los-3"), Some(("LOS".into(), 3)));
    assert_eq!(Keys::parse("LOS-0"), None);
    assert_eq!(Keys::parse("L-1"), None);
    assert_eq!(Keys::parse("LOS12"), None);
    assert_eq!(Keys::parse("1AB-2"), None);
}

#[test]
fn a_taken_key_gets_a_number_that_still_fits() {
    let near: Vec<String> = Keys::near("LOS").collect();
    assert_eq!((near[0].as_str(), near.len()), ("LOS2", 98));
    let long: Vec<String> = Keys::near("ABCDEF").collect();
    assert_eq!(long.first().map(String::as_str), Some("ABCDE2"));
    assert_eq!(long.last().map(String::as_str), Some("ABCDE9"));
}
