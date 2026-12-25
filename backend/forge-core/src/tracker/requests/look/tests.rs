use super::*;

#[test]
fn a_name_is_short_and_trimmed() {
    assert_eq!(Look::name(None, "state"), Ok(None));
    assert_eq!(Look::name(Some(" QA "), "state"), Ok(Some("QA".into())));
    assert!(Look::name(Some(&"ž".repeat(40)), "state").is_ok());
    for bad in [" ", &"x".repeat(41)] {
        assert_eq!(
            Look::name(Some(bad), "view"),
            Err(Refusal::bad("A view name is 1 to 40 characters."))
        );
    }
}

#[test]
fn a_colour_is_six_hex_digits_or_none() {
    for good in [None, Some(""), Some("#a0B1c2")] {
        assert_eq!(Look::check_color(good), Ok(()));
    }
    for bad in ["a0b1c2d", "#a0b1c", "#a0b1cg", "#a0b1ž"] {
        assert_eq!(
            Look::check_color(Some(bad)),
            Err(Refusal::bad("A colour is #rrggbb."))
        );
    }
}
