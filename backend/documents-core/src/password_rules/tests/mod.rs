use alloc::{
    string::{String, ToString},
    vec,
    vec::Vec,
};

use super::{Check, PasswordRules, Rule, Setting};

mod basics;

#[derive(serde::Deserialize)]
struct Case {
    check: Check,
    password: String,
    name: String,
    now: u64,
    met: bool,
}

/// A set of rules, the example it is saved with, and part of the refusal.
#[derive(serde::Deserialize)]
struct Save {
    rules: Vec<Rule>,
    example: String,
    refusal: Option<String>,
}

#[derive(serde::Deserialize)]
struct Shared {
    cases: Vec<Case>,
    saves: Vec<Save>,
    /// Fine for whoever saves it, and impossible for Eva.
    others: Save,
}

fn shared() -> Shared {
    serde_json::from_str(include_str!("../../../../password-rules.json")).expect("the shared cases")
}

fn rule(check: Check) -> Rule {
    Rule {
        label: String::new(),
        check,
    }
}

fn eva() -> Setting<'static> {
    Setting {
        name: "eva",
        now: 1_766_430_000,
    }
}

fn saved(rules: Vec<Rule>, example: &str) -> Result<(), String> {
    PasswordRules { rules }.validate(example, eva())
}

#[test]
fn every_shared_case_comes_out_as_written() {
    for (line, case) in shared().cases.into_iter().enumerate() {
        let setting = Setting {
            name: &case.name,
            now: case.now,
        };
        assert_eq!(
            case.check.met(&case.password, setting),
            case.met,
            "case {line}: {:?}",
            case.check
        );
        case.check.validate().expect("a rule that can be saved");
    }
}

#[test]
fn rules_are_saved_only_with_a_password_that_keeps_them() {
    for (line, save) in shared().saves.into_iter().enumerate() {
        let answer = saved(save.rules, &save.example);
        match (answer, save.refusal) {
            (Ok(()), None) => {}
            (Err(why), Some(part)) => {
                assert!(why.contains(&part), "save {line}: {why}");
                assert!(!why.contains(&save.example), "save {line} quotes it");
            }
            (answer, _) => panic!("save {line}: {answer:?}"),
        }
    }
}

#[test]
fn rules_that_leave_somebody_without_a_password_are_refused() {
    let case = shared().others;
    let rules = PasswordRules { rules: case.rules };
    let example = &case.example;
    let now = eva().now;
    assert_eq!(rules.suit(example, now, ["matus", "ida"]), Ok(()));
    let why = rules.suit(example, now, ["matus", "eva"]).unwrap_err();
    assert!(why.contains(case.refusal.as_deref().unwrap()), "{why}");
}

#[test]
fn only_the_name_rule_is_tried_for_every_person() {
    let rule = |check| Rule {
        label: String::new(),
        check,
    };
    let rules = PasswordRules {
        rules: vec![
            rule(Check::Length { min: 128 }),
            rule(Check::Pattern {
                regex: "^$".to_string(),
            }),
            rule(Check::AvoidsName {}),
        ],
    };
    let now = eva().now;
    assert_eq!(rules.suit("river", now, ["matus", "ida"]), Ok(()));
    assert!(rules.suit("river", now, ["matus", "river"]).is_err());
}

#[test]
fn a_rule_out_of_bounds_is_refused() {
    let words = |any: &[&str]| Check::Avoids {
        any: any.iter().map(ToString::to_string).collect(),
    };
    for check in [
        Check::Length { min: 0 },
        Check::Length { min: 129 },
        Check::DigitSum { total: 10_000 },
        words(&[]),
        words(&[" "]),
        words(&["two\nlines"]),
        words(&["x"; 51]),
        Check::Pattern {
            regex: "(".to_string(),
        },
        Check::Pattern {
            regex: String::new(),
        },
    ] {
        assert!(check.validate().is_err(), "{check:?}");
    }
    let many = vec![rule(Check::Month {}); 31];
    let why = saved(many, &shared().saves[0].example).unwrap_err();
    assert!(why.contains("at most 30 rules"), "{why}");
}

#[test]
fn an_unknown_kind_or_field_is_not_read_as_a_rule() {
    for bad in [
        r#"{"rules":[{"check":{"kind":"wordle"}}]}"#,
        r#"{"rules":[{"check":{"kind":"month","total":3}}]}"#,
        r#"{"rules":[{"check":{"kind":"digitSum"}}]}"#,
    ] {
        assert!(serde_json::from_str::<PasswordRules>(bad).is_err(), "{bad}");
    }
}
