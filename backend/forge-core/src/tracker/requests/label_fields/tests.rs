use super::*;

#[test]
fn a_new_label_needs_a_name_and_a_change_does_not() {
    let mut label = LabelFields::default();
    assert_eq!(label.new_name(), Err(Refusal::bad("A label needs a name.")));
    assert_eq!(label.changed_name(), Ok(None));
    assert!(!label.says_more());
    label.name = Some(" bug ".into());
    label.color = Some("red".into());
    assert_eq!(label.new_name(), Err(Refusal::bad("A colour is #rrggbb.")));
    label.color = Some("#ff0000".into());
    assert_eq!(label.new_name(), Ok("bug".into()));
    assert!(label.says_more());
}
