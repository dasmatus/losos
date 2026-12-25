use super::{MediumDefault, Setting};
use alloc::string::String;

#[test]
fn a_blank_variable_is_unset() {
    for blank in [None, Some(String::new()), Some(" \n".into())] {
        assert_eq!(Setting::verbatim(blank.clone()), None);
        assert_eq!(Setting::trimmed(blank), None);
    }
    assert_eq!(Setting::verbatim(Some("a ".into())).as_deref(), Some("a "));
    assert_eq!(Setting::trimmed(Some(" a\n".into())).as_deref(), Some("a"));
}

#[test]
fn the_keyfile_is_where_every_other_part_of_the_box_reads_it() {
    assert_eq!(MediumDefault::Keyfile.as_str(), "/etc/keys/persist-keyfile");
    assert_eq!(
        MediumDefault::TargetRel.as_str(),
        "modules/install-target.nix"
    );
}
