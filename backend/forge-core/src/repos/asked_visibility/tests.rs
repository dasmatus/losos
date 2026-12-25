use super::*;

#[test]
fn the_word_and_the_flag_may_not_disagree() {
    let asked = AskedVisibility::read;
    assert_eq!(asked(None, None), Ok(None));
    assert_eq!(asked(None, Some(true)), Ok(Some(Visibility::Private)));
    assert_eq!(asked(None, Some(false)), Ok(Some(Visibility::Public)));
    assert_eq!(
        asked(Some(" internal "), Some(true)),
        Ok(Some(Visibility::Internal))
    );
    assert_eq!(
        *asked(Some("internal"), Some(false)).unwrap_err().message(),
        "A internal repository cannot have private set to false."
    );
    assert_eq!(asked(Some("public"), Some(true)).unwrap_err().status(), 422);
    assert_eq!(
        *asked(Some("secret"), None).unwrap_err().message(),
        "\"secret\" is not a visibility: private, internal or public."
    );
}
