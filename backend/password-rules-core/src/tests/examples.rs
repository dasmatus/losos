use alloc::vec::Vec;

use super::Ask;
use crate::{Example, Program};

#[test]
fn every_example_is_a_rule_under_the_sentence_it_is_given() {
    let says = "Deň \"s\" \\ rybou 🐟";
    for id in Example::ids() {
        let script = Example::named(id).expect(id).script(says);
        assert!(!script.contains("NUMBER"), "{id}: {script}");
        let program = Program::read(&script).expect(id);
        for password in ["", "Og-Pb 🐛", "2024-MCMXCIV-may"] {
            let rules = program.judge(password, Ask::eva()).expect(id);
            let sentences: Vec<_> = rules.iter().map(crate::Outcome::says).collect();
            assert_eq!(sentences, [says], "{id}");
        }
    }
    assert_eq!(Example::named("wordle"), None);
}

/// The slowest text a password can be: 256 bytes, all of it numbers.
#[test]
fn every_example_together_takes_the_longest_password() {
    let all: Vec<_> = Example::ids()
        .filter_map(Example::named)
        .map(|example| example.script("one"))
        .collect();
    for letter in ["2", "M", "O"] {
        let password = letter.repeat(256);
        let rules = Ask::judged(&all.join("\n"), &password).map(|rules| rules.len());
        assert_eq!(rules, Ok(all.len()), "{letter}");
    }
}

#[test]
fn a_good_handful_of_the_games_rules_fit_one_password() {
    let password = "may🥚2024Shell-VxVII-He-9🐛🐛🐛8";
    for id in [
        "digits-25",
        "month",
        "roman",
        "sponsor",
        "roman-35",
        "element",
        "leap-year",
        "egg",
        "caterpillars",
        "no-name",
    ] {
        let script = Example::named(id).expect(id).script(id);
        assert_eq!(Ask::judged(&script, password), Ok([true].into()), "{id}");
    }
}
