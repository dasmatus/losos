use super::{Check, PasswordRules, Rule, Setting};

#[derive(serde::Deserialize)]
struct Case {
    check: Check,
    password: String,
    name: String,
    now: u64,
    met: bool,
}

#[derive(serde::Deserialize)]
struct Cases {
    cases: Vec<Case>,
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
    let shared: Cases =
        serde_json::from_str(include_str!("../../password-rules.json")).expect("the shared cases");
    for case in shared.cases {
        let setting = Setting {
            name: &case.name,
            now: case.now,
        };
        assert_eq!(
            case.check.met(&case.password, setting),
            case.met,
            "{:?} on {:?}",
            case.check,
            case.password
        );
        case.check.validate().expect("a rule that can be saved");
    }
}

#[test]
fn rules_are_saved_only_with_a_password_that_keeps_them() {
    let sum = || rule(Check::DigitSum { total: 25 });
    assert_eq!(saved(vec![sum()], "Salmon-river-997"), Ok(()));
    let short = saved(vec![sum()], "S-997a").unwrap_err();
    assert!(short.contains("at least 12"), "{short}");
    let wrong = saved(vec![sum()], "Salmon-river-42").unwrap_err();
    assert!(wrong.contains("add up to 25"), "{wrong}");
    assert!(!wrong.contains("Salmon"), "{wrong}");
    let clash = vec![sum(), rule(Check::DigitSum { total: 26 })];
    assert!(saved(clash, "Salmon-river-997").is_err());
    assert_eq!(saved(Vec::new(), ""), Ok(()), "no rules need no example");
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
    assert!(saved(many, "Salmon-may-river-1").is_err());
}

#[test]
fn a_refusal_is_in_the_administrators_words_when_there_are_some() {
    let mut own = rule(Check::Month {});
    own.label = "Name a month, please".to_string();
    let rules = PasswordRules { rules: vec![own] };
    let why = rules.keep("Salmon-river-42", eva()).unwrap_err();
    assert!(why.ends_with("Name a month, please"), "{why}");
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
