use super::super::fixtures::Garden;
use super::*;

#[test]
fn an_old_level_is_no_clearance() {
    let old = r#"{"slug":"g","display":"G","clearance":"everyday","owner":"eva"}"#;
    assert!(serde_json::from_str::<Assistant>(old).is_err());
}

#[test]
fn a_slug_is_letters_digits_and_dash() {
    assert!(Garden::gardener().checked().is_ok());
    for slug in ["Gardener!", "-a"] {
        let bad = Assistant {
            slug: slug.into(),
            ..Garden::gardener()
        };
        assert!(bad.checked().is_err(), "{slug}");
    }
}

#[test]
fn a_bot_color_and_icon_are_from_the_fixed_sets() {
    let good = Assistant {
        color: "teal".into(),
        icon: "leaf".into(),
        ..Garden::gardener()
    };
    assert!(good.checked().is_ok());
    let bad = Assistant {
        color: "neon".into(),
        ..good.clone()
    };
    assert!(bad.checked().is_err());
    let bad = Assistant {
        icon: "not-an-icon".into(),
        ..good
    };
    assert!(bad.checked().is_err());
}
