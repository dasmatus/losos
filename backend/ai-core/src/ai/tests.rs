use super::*;
use alloc::string::ToString;

fn with_flags(pairs: &'static [(&str, &str)]) -> Switches<impl Fn(&str) -> Option<String>> {
    Switches::of(|name| {
        let (_, value) = pairs.iter().find(|(known, _)| *known == name)?;
        Some(value.to_string())
    })
}

#[test]
fn unset_flags_block_nothing() {
    let ai = with_flags(&[]);
    assert!(!ai.disable());
    assert!(!ai.blocked("BUILDER"));
    assert!(!ai.blocked("ISSUES"));
    assert!(ai.allowed("OFFICE"));
}

#[test]
fn master_on_blocks_every_feature() {
    let ai = with_flags(&[("LOSOS_AI_DISABLE", "1"), ("LOSOS_AI_OFFICE", "1")]);
    assert!(ai.disable());
    assert!(ai.blocked("OFFICE"));
    assert!(ai.blocked("ASSISTANT"));
    assert!(ai.blocked("ISSUES"));
    assert!(ai.blocked("REVIEW"));
    let view = ai.view();
    assert_eq!(view["disable"], true);
    assert_eq!(view["office"], false);
    assert_eq!(view["issues"], false);
}

#[test]
fn master_off_office_on_issues_off() {
    let ai = with_flags(&[
        ("LOSOS_AI_DISABLE", "0"),
        ("LOSOS_AI_OFFICE", "1"),
        ("LOSOS_AI_ASSISTANT", "0"),
        ("LOSOS_AI_ISSUES", "0"),
        ("LOSOS_AI_REVIEW", "0"),
    ]);
    assert!(!ai.disable());
    assert!(ai.allowed("OFFICE"));
    assert!(ai.blocked("ASSISTANT"));
    assert!(ai.blocked("ISSUES"));
    assert!(ai.blocked("REVIEW"));
    let view = ai.view();
    assert_eq!(view["disable"], false);
    assert_eq!(view["office"], true);
    assert_eq!(view["assistant"], false);
    assert_eq!(view["issues"], false);
}
