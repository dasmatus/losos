use super::Ask;
use crate::PasswordRules;

#[test]
fn rules_are_saved_only_with_a_password_that_keeps_them() {
    let digits = "rule \"Two digits\" { password.digits() >= 2 }";
    for (script, example, refusal) in [
        (digits, "Salmon-river-42", None),
        ("  \n", "", None),
        (digits, "S-42a", Some("at least 12")),
        (
            digits,
            "Salmon-river-4",
            Some("this box's rule: Two digits"),
        ),
        (
            "// nothing yet",
            "Salmon-river-42",
            Some("at least one rule"),
        ),
        (
            "password.len() > 3",
            "Salmon-river-42",
            Some("at least one rule"),
        ),
        ("rule \"a\" {", "Salmon-river-42", Some("line 1")),
    ] {
        match (Ask::saved(script, example), refusal) {
            (Ok(()), None) => {}
            (Err(why), Some(part)) => {
                assert!(why.contains(part), "{script}: {why}");
                assert!(!why.contains("river"), "{script} quotes it: {why}");
            }
            (answer, _) => panic!("{script}: {answer:?}"),
        }
    }
    let rule = "rule \"a\" { true }\n";
    assert_eq!(Ask::saved(&rule.repeat(30), "Salmon-river-42"), Ok(()));
    let why = Ask::saved(&rule.repeat(31), "Salmon-river-42").unwrap_err();
    assert!(why.contains("at most 30 rules"), "{why}");
    let why = Ask::saved(&"//".repeat(40_000), "Salmon-river-42").unwrap_err();
    assert!(why.contains("at most 64 KiB"), "{why}");
}

#[test]
fn rules_that_leave_somebody_without_a_password_are_refused() {
    let rules = PasswordRules::new(
        "rule \"Eva\" { password.has(\"eva\") }\nrule \"No name\" { !password.has(name) }",
    );
    let example = "Eva-salmon-river-42";
    assert_eq!(rules.suit(example, Ask::eva(), ["matus", "ida"]), Ok(()));
    let why = rules
        .suit(example, Ask::eva(), ["matus", "eva"])
        .unwrap_err();
    assert!(why.contains("would not do for eva"), "{why}");
}

#[test]
fn rules_that_stop_working_let_no_password_through() {
    let rules = PasswordRules::new("rule \"a\" {");
    let why = rules.keep("Salmon-river-42", Ask::eva()).unwrap_err();
    assert!(why.contains("password rules cannot be read"), "{why}");
}

#[test]
fn rules_are_kept_as_their_script() {
    let rules = PasswordRules::new("rule \"a\" { true }");
    let kept = serde_json::to_string(&rules).expect("JSON");
    assert_eq!(kept, r#"{"script":"rule \"a\" { true }"}"#);
    assert_eq!(
        serde_json::from_str::<PasswordRules>(&kept).ok(),
        Some(rules)
    );
    assert_eq!(PasswordRules::default().script(), "");
}
