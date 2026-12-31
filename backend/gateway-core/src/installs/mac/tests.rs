use std::string::ToString as _;

use super::Mac;

#[test]
fn a_mac_has_one_spelling() {
    let mac = Mac::read("52-54-00-12-34-AB").unwrap();
    assert_eq!(mac.to_string(), "52:54:00:12:34:ab");
    for bad in [
        "",
        "52:54:00:12:34",
        "52:54:00:12:34:zz",
        "5:254:00:12:34:56",
        "52:54:00:12:34:56:78",
    ] {
        assert!(Mac::read(bad).is_none(), "{bad}");
    }
}
