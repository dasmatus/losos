use super::*;

#[test]
fn every_entry_has_its_three_languages_and_an_other_form() {
    for (key, e) in messages::TUI
        .iter()
        .chain(self_update::SelfUpdate::messages().iter())
        .chain(web::WEB.iter())
    {
        for text in [e.en, e.sk, e.de] {
            if let Text::Plural(forms) = text {
                assert!(
                    forms.iter().any(|(f, _)| *f == "other"),
                    "{key} has no other form"
                );
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    for (key, _) in messages::TUI
        .iter()
        .chain(self_update::SelfUpdate::messages().iter())
    {
        assert!(seen.insert(*key), "{key} is listed twice");
        assert!(key.starts_with("tui."), "{key} is not a tui. key");
    }
}

#[test]
fn plurals_follow_each_language() {
    assert_eq!(
        template("tui.ago.seconds", &[("count", Arg::Num(1.0))], Locale::En),
        "{count} second"
    );
    assert_eq!(
        template("tui.ago.seconds", &[("count", Arg::Num(3.0))], Locale::Sk),
        "{count} sekundy"
    );
    assert_eq!(
        template("tui.ago.seconds", &[("count", Arg::Num(5.0))], Locale::Sk),
        "{count} sekúnd"
    );
    assert_eq!(
        template("tui.ago.seconds", &[("count", Arg::Num(5.0))], Locale::De),
        "{count} Sekunden"
    );
}

#[test]
fn numbers_and_sizes_read_as_the_language_writes_them() {
    assert_eq!(format_number(48213.0, Locale::En), "48,213");
    assert_eq!(format_number(48213.0, Locale::De), "48.213");
    assert_eq!(format_number(48213.0, Locale::Sk), "48\u{a0}213");
    assert_eq!(format_number_with(1.5, Locale::De, Some(1), false), "1,5");
    set_locale(Locale::En);
    assert_eq!(format_bytes(Some(131.0 * 1024f64.powi(3))), "131 GB");
    assert_eq!(format_bytes(Some(1.5 * 1024f64.powi(4))), "1.5 TB");
    assert_eq!(format_bytes(None), "-");
}

#[test]
fn folding_and_dashes() {
    assert_eq!(fold("Úložisko Sieť"), "ulozisko siet");
    assert_eq!(plain_dashes("one — two"), "one, two");
    assert_eq!(
        interpolate("{a} and {b} {", &[("a", "x".into())], Locale::En),
        "x and {b} {"
    );
}

#[test]
fn the_locale_comes_from_the_flag_then_the_environment() {
    let env = |v: &'static str| move |name: &str| (name == "LANG").then(|| v.to_string());
    assert_eq!(Locale::detect(Some("de"), env("sk_SK.UTF-8")), Locale::De);
    assert_eq!(Locale::detect(None, env("sk_SK.UTF-8")), Locale::Sk);
    assert_eq!(Locale::detect(None, env("fr_FR.UTF-8")), Locale::En);
    assert_eq!(Locale::detect(None, |_| None), Locale::En);
}
