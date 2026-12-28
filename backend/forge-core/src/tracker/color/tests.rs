use super::LabelColor;

#[test]
fn usual_names_have_usual_colours_and_the_rest_keep_theirs() {
    assert_eq!(LabelColor::of("Bug"), "#d1453b");
    assert_eq!(LabelColor::of("easy"), "#3a9a5b");
    // 7 * 31 + 'a' is 314, and 314 % 8 is 2.
    assert_eq!(LabelColor::of("a"), "#2f7de1");
    assert_eq!(LabelColor::of("garden"), LabelColor::of("Garden"));
}

#[test]
fn a_colour_gets_its_hash_once() {
    assert_eq!(LabelColor::hashed("ee0701"), "#ee0701");
    assert_eq!(LabelColor::hashed("#ee0701"), "#ee0701");
    assert_eq!(LabelColor::hashed(""), "");
}
