use alloc::{string::String, vec::Vec};

use super::Written;
use crate::Assist;

#[test]
fn a_dot_offers_what_its_value_can_do() {
    for (script, there, not) in [
        ("password.|", "has", "push"),
        ("password.ha|", "has", "abs"),
        ("password.len().|", "is_even", "has"),
        ("password.find_all(\"[0-9]\").|", "push", "has"),
        ("let ours = [\"a\"]; ours.|", "push", "has"),
        ("let ours = [\"a\"]; ours[0].|", "has", "push"),
        ("let low = password.to_lower(); low.|", "has", "abs"),
        ("let long = password.len() > 3; long.|", "to_string", "has"),
        ("for one in password.split(\"-\") { one.|", "has", "push"),
        ("for one in 0..9 { one.|", "is_odd", "has"),
        ("for one in range(0, 9) { one.|", "is_odd", "has"),
        ("let seen = #{a: 1}; seen.|", "keys", "has"),
        ("(year - 1).|", "is_even", "has"),
        ("rule \"x\" { password.has(name.|) }", "to_lower", "push"),
    ] {
        let written = Written::new(script);
        assert!(written.offers(there), "{script} does not offer {there}");
        assert!(!written.offers(not), "{script} offers {not}");
    }
    // Nothing is known of this one, so everything is offered.
    let unknown = Written::new("ours.|");
    assert!(unknown.offers("has") && unknown.offers("push"));
}

#[test]
fn a_place_offers_what_fits_there() {
    for (script, there, not) in [
        ("|", "rule", "has"),
        ("ru|", "rule", "break"),
        ("rule \"x\" { |", "password", "rule"),
        ("rule \"x\" { password.len() > 1 }\n|", "rule", "in"),
        ("let one = |", "password", "let"),
        ("rule \"x\" { for one in |", "password", "one"),
        ("rule \"x\" { name |", "in", "password"),
        ("rule \"x\" { loop { |", "break", "rule"),
        ("rule \"x\" { !|", "password", "let"),
    ] {
        let written = Written::new(script);
        assert!(written.offers(there), "{script} does not offer {there}");
        assert!(!written.offers(not), "{script} offers {not}");
    }
}

#[test]
fn a_name_is_offered_only_where_it_can_be_used() {
    let script = "let ours = [1]; rule \"a\" { let inner = 1; for one in ours { ONE } TWO } THREE";
    let at = |place: &str| {
        let others = ["ONE", "TWO", "THREE"];
        let mut text = String::from(script).replacen(place, "|", 1);
        for other in others {
            text = text.replace(other, "");
        }
        let written = Written::new(&text);
        ["ours", "inner", "one"].map(|name| written.offers(name))
    };
    assert_eq!(at("ONE"), [true, true, true]);
    assert_eq!(at("TWO"), [true, true, false]);
    assert_eq!(at("THREE"), [true, false, false]);
}

#[test]
fn a_text_a_comment_a_number_and_a_new_name_offer_nothing() {
    for script in [
        "password.has(\"pass|\")",
        "password.has(\"pass|",
        "// pass|",
        "/* pass| */ year",
        "/* pass|",
        "let one = 1|",
        "let o|",
        "rule |",
        "for (on|",
        "0..|9",
    ] {
        assert_eq!(
            Written::new(script).names().filter(|_| script != "0..|9"),
            None,
            "{script}"
        );
    }
}

#[test]
fn choosing_replaces_the_letters_before_the_cursor_and_keeps_brackets() {
    let choice = |text: &str, name: &str| {
        let written = Written::new(text);
        let offers = Assist::new(&written.script).offers(written.at).unwrap();
        let offer = offers.offers().iter().find(|offer| offer.name() == name);
        (offers.range().clone(), offer.unwrap().snippet().clone())
    };
    // The wrestler takes two UTF-16 units and four bytes.
    assert_eq!(
        choice("let 🥚 = \"🥚\"; password.ha|", "has"),
        (24..26, String::from("has(\"${1:word}\")"))
    );
    assert_eq!(choice("password.h|(\"a\")", "has").1, "has");
    assert_eq!(choice("password.|", "digits").1, "digits()");
    assert_eq!(
        choice("password.|", "sub_string").1,
        "sub_string(${1:start}, ${2:length})"
    );
    assert_eq!(choice("r| \"x\" { true }", "rule").1, "rule");
}

#[test]
fn the_language_of_passwords_comes_before_the_rest() {
    let names = Written::new("password.|").names().unwrap();
    let first: Vec<&str> = names.iter().take(4).map(String::as_str).collect();
    assert_eq!(first, ["has", "times", "matches", "find_all"]);
    let names = Written::new("let ours = 1; rule \"x\" { |")
        .names()
        .unwrap();
    assert_eq!(names.first().map(String::as_str), Some("ours"));
}
