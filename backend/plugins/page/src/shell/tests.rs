use super::*;

#[test]
fn prefs_round_trip_and_refuse_junk() {
    let p = Prefs::parse("theme=dark&lang=sk&rail=1&off=mesh.notpm");
    assert_eq!(p.theme, Theme::Dark);
    assert_eq!(p.lang, Some(Locale::Sk));
    assert!(p.rail);
    assert!(p.is_off("mesh"));
    assert_eq!(Prefs::parse(&p.encode()), p);
    let junk = Prefs::parse("theme=<x>&lang=xx&off=a\"b.c");
    assert_eq!(junk.theme, Theme::Auto);
    assert_eq!(junk.lang, None);
    assert_eq!(junk.off, vec!["c".to_string()]);
}

#[test]
fn the_index_names_the_stylesheet_and_the_logo() {
    let index = r#"<head><link rel="icon" type="image/png" href="/assets/losos-AB.png"><script src="/theme-boot.js"></script><link rel="stylesheet" crossorigin href="/assets/styles-CD.css"><link rel="stylesheet" href="https://evil/x.css"></head>"#;
    let a = Assets::from_index(index);
    assert_eq!(a.logo, "/assets/losos-AB.png");
    assert_eq!(a.styles, vec!["/assets/styles-CD.css".to_string()]);
}

#[test]
fn addresses_map_onto_the_base() {
    assert_eq!(href("/"), "/basic/");
    assert_eq!(href("/storage"), "/basic/storage");
    assert_eq!(href("/office/"), "/basic/office");
}

fn frame_with<'a>(
    m: &'a Messages,
    assets: &'a Assets,
    prefs: &'a Prefs,
    nav: &'a [NavEntry],
    person: Option<&'a Person>,
) -> Frame<'a> {
    Frame {
        m,
        assets,
        prefs,
        here: "/basic/",
        title: "LosOS",
        person,
        nav,
        tabs: &["overview", "storage"],
        rail_moved: false,
        refresh: None,
        pins: None,
        page: None,
        box_name: None,
    }
}

#[test]
fn a_page_has_no_script_and_escapes_the_person() {
    let m = Messages::from_pairs(Locale::En, &[("shell.signOut", "Sign out")]);
    let assets = Assets {
        styles: vec!["/assets/s.css".into()],
        logo: "/assets/l.png".into(),
    };
    let prefs = Prefs {
        theme: Theme::Dark,
        ..Prefs::default()
    };
    let nav = vec![
        NavEntry {
            key: "overview".into(),
            href: Some(href("/")),
            label: "Overview".into(),
            glyph: icons::HOME_01,
            current: true,
            ..NavEntry::default()
        },
        NavEntry {
            key: "settings".into(),
            label: "Settings".into(),
            glyph: icons::SETTINGS_01,
            rail_href: Some(href("/settings")),
            children: vec![NavEntry {
                key: "network".into(),
                href: Some(href("/settings/network")),
                label: "Network".into(),
                glyph: icons::GLOBE_02,
                ..NavEntry::default()
            }],
            ..NavEntry::default()
        },
    ];
    let person = Person {
        label: "<b>Eve</b>".into(),
        tip: "tip".into(),
        initial: Some("E".into()),
        account: true,
        ..Person::default()
    };
    let f = frame_with(&m, &assets, &prefs, &nav, Some(&person));
    let html = page(&f, Html::text("hello")).into_string();
    assert!(html.starts_with("<!doctype html><html lang=\"en\" data-theme=\"dark\""));
    assert!(!html.contains("<script"));
    assert!(!html.contains(" style="));
    assert!(html.contains("&lt;b&gt;Eve&lt;/b&gt;"));
    assert!(html.contains("href=\"/assets/s.css\""));
    assert!(html.contains("for=\"fold-d-settings\""));
    assert!(html.contains("id=\"fold-p-settings\""));
    assert!(html.contains("action=\"/basic/sign-out\""));
    // No colour picked: the box's teal, so no attribute.
    assert!(!html.contains("data-person-accent"));

    // A picked colour is the page's accent; anything else is not.
    let picked = Person {
        page_accent: Some("rose".into()),
        ..person.clone()
    };
    let f = frame_with(&m, &assets, &prefs, &nav, Some(&picked));
    let html = page(&f, Html::text("hello")).into_string();
    assert!(html.starts_with(
        "<!doctype html><html lang=\"en\" data-theme=\"dark\" data-person-accent=\"rose\" data-basic"
    ));
    for odd in ["teal", "mauve", "rose\" onload=\"x"] {
        let other = Person {
            page_accent: Some(odd.into()),
            ..person.clone()
        };
        let f = frame_with(&m, &assets, &prefs, &nav, Some(&other));
        assert!(!page(&f, Html::text("hello"))
            .into_string()
            .contains("data-person-accent"));
    }
}

#[test]
fn person_card_has_the_banner_behind_it_and_no_arrow() {
    let m = Messages::from_pairs(Locale::En, &[]);
    let assets = Assets::default();
    let prefs = Prefs::default();
    let person = Person {
        label: "Eve".into(),
        tip: "tip".into(),
        initial: Some("E".into()),
        accent: Some("rose".into()),
        banner: Some("/api/profiles/eve/banner?v=2".into()),
        ..Person::default()
    };
    let f = frame_with(&m, &assets, &prefs, &[], Some(&person));
    let card = PersonMenu::build()
        .frame(&f)
        .person(&person)
        .full(true)
        .done()
        .render()
        .into_string();
    assert!(card.contains("data-slot=\"person-card-backdrop\" data-accent=\"rose\""));
    assert!(card.contains("src=\"/api/profiles/eve/banner?v=2\""));
    assert!(!card.contains(icons::ARROW_DOWN_01));

    // No banner: the colour's wash alone, and the bar's compact menu
    // keeps its arrow and no backdrop.
    let plain = Person {
        banner: None,
        ..person.clone()
    };
    let card = PersonMenu::build()
        .frame(&f)
        .person(&plain)
        .full(true)
        .done()
        .render()
        .into_string();
    assert!(card.contains("person-card-backdrop"));
    assert!(!card.contains("person-card-banner"));
    let bar = PersonMenu::build()
        .frame(&f)
        .person(&person)
        .full(false)
        .done()
        .render()
        .into_string();
    assert!(!bar.contains("person-card-backdrop"));
    assert!(bar.contains(icons::ARROW_DOWN_01));
}
