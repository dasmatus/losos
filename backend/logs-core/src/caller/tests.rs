use std::string::ToString;
use std::vec;

use super::Caller;
use crate::key::SpareKey;

impl Caller {
    /// Who sends these headers, on a box that names people.
    fn of(headers: &[(&str, &'static str)]) -> Caller {
        let header = |name: &str| {
            let found = headers.iter().find(|(known, _)| *known == name);
            found.map_or("", |(_, value)| value)
        };
        Caller::read(header, true, SpareKey::read("abc").as_ref())
    }

    fn person(groups: &str) -> Caller {
        Caller::Person {
            name: "eva".to_string(),
            groups: groups.to_string(),
        }
    }
}

#[test]
fn the_spare_key_comes_before_the_person() {
    let eva = ("remote-user", "eva");
    let key = ("authorization", "Bearer abc");
    assert_eq!(Caller::of(&[eva, key]), Caller::Spare);
    let wrong = ("authorization", "Bearer abd");
    assert_eq!(Caller::of(&[eva, wrong]), Caller::person(""));
    assert_eq!(Caller::of(&[wrong]), Caller::Nobody);
    assert_eq!(Caller::of(&[]), Caller::Nobody);
}

#[test]
fn a_box_without_a_key_or_a_login_believes_no_header() {
    let header = |name: &str| match name {
        "authorization" => "Bearer ",
        "remote-user" => "eva",
        _ => "",
    };
    assert_eq!(Caller::read(header, false, None), Caller::Nobody);
}

#[test]
fn only_the_administrators_group_makes_one() {
    assert!(Caller::Spare.admin_by_groups());
    assert!(Caller::person("losos-chat, losos-admins").admin_by_groups());
    for groups in ["", "losos-viewers", "losos-admins-not", "xlosos-admins"] {
        assert!(!Caller::person(groups).admin_by_groups(), "{groups}");
    }
    assert!(!Caller::Nobody.admin_by_groups());
}

#[test]
fn lososd_hears_the_same_person() {
    let key = SpareKey::read("abc");
    let from = ("X-Real-IP", "10.0.0.7".to_string());
    assert_eq!(
        Caller::Spare.headers("10.0.0.7", key.as_ref()),
        vec![from.clone(), ("Authorization", "Bearer abc".to_string())]
    );
    assert_eq!(
        Caller::person("losos-viewers").headers("10.0.0.7", key.as_ref()),
        vec![
            from.clone(),
            ("Remote-User", "eva".to_string()),
            ("Remote-Groups", "losos-viewers".to_string()),
        ]
    );
    assert_eq!(Caller::Nobody.headers("10.0.0.7", key.as_ref()), vec![from]);
}
