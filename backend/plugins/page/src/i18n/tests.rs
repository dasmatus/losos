use super::*;

#[test]
fn accept_language_picks_the_first_language_the_box_has() {
    assert_eq!(
        Locale::from_accept_language("fr-FR,sk;q=0.8,en;q=0.5"),
        Locale::Sk
    );
    assert_eq!(Locale::from_accept_language("de-AT"), Locale::De);
    assert_eq!(
        Locale::from_accept_language("en;q=0.1,de;q=0.9"),
        Locale::De
    );
    assert_eq!(Locale::from_accept_language(""), Locale::En);
}

#[test]
fn plurals_and_placeholders() {
    let json = br#"{"x":{"one":"{count} change","few":"{count} zmeny","other":"{count} changes"},"hi":"Hi {name}"}"#;
    let en = Messages::parse(Locale::En, json);
    assert_eq!(en.tv("x", &[("count", Var::Number(1))]), "1 change");
    assert_eq!(en.tv("x", &[("count", Var::Number(1200))]), "1,200 changes");
    let sk = Messages::parse(Locale::Sk, json);
    assert_eq!(sk.tv("x", &[("count", Var::Number(3))]), "3 zmeny");
    assert_eq!(en.tv("hi", &[("name", "<Matus>".into())]), "Hi <Matus>");
    assert_eq!(en.t("missing"), "missing");
    assert_eq!(en.tv("hi", &[]), "Hi {name}");
}
