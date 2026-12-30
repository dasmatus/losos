use super::super::LabelNames;
use alloc::string::ToString;
use alloc::vec::Vec;

impl LabelNames {
    fn of(names: &[&str]) -> LabelNames {
        LabelNames::new(names.iter().map(ToString::to_string).collect())
    }
}

#[test]
fn a_label_is_named_once_whatever_its_case() {
    assert_eq!(
        LabelNames::of(&[" bug", "Docs", "BUG"]).check().unwrap(),
        ["bug", "Docs"]
    );
    assert_eq!(LabelNames::of(&[]).check(), Ok(Vec::new()));
}

#[test]
fn a_label_has_a_name_of_a_sensible_length() {
    assert!(LabelNames::of(&["bug", " "]).check().is_err());
    assert!(LabelNames::of(&[&"a".repeat(51)]).check().is_err());
}
