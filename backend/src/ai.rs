//! The AI master switch and each feature's own toggle, as lososd and
//! losos-repos read them from the environment `modules/ai.nix` writes.
//!
//! Production always sets `LOSOS_AI_*`. Tests that only set the older
//! `LOSOS_BUILDER_URL` / `LOSOS_TAG` names leave the new ones unset: then
//! a feature is not blocked, so those tests keep working. A `"1"` on
//! `LOSOS_AI_DISABLE` turns every feature off; a `"0"` on a feature's own
//! name turns only that one off.

use serde_json::{json, Value};

fn flag(name: &str) -> Option<bool> {
    match std::env::var(name) {
        Ok(v) => match v.trim() {
            "1" | "true" | "yes" => Some(true),
            "0" | "false" | "no" => Some(false),
            _ => None,
        },
        Err(_) => None,
    }
}

/// The master switch is on: no AI feature may run.
#[must_use]
pub fn disable() -> bool {
    flag("LOSOS_AI_DISABLE") == Some(true)
}

/// Whether this feature is refused: the master switch, or its own toggle
/// set to off. Unset means "not refused here"; the older env vars still
/// decide whether the feature has a model.
#[must_use]
pub fn blocked(feature: &str) -> bool {
    if disable() {
        return true;
    }
    matches!(flag(&format!("LOSOS_AI_{feature}")), Some(false))
}

/// Whether this feature may run: not the master switch, and not its own
/// toggle set to off.
#[must_use]
pub fn allowed(feature: &str) -> bool {
    !blocked(feature)
}

/// `GET /api/ai`: the master switch and each feature as they are now.
#[must_use]
pub fn view() -> Value {
    json!({
        "disable": disable(),
        "office": allowed("OFFICE"),
        "assistant": allowed("ASSISTANT"),
        "builder": allowed("BUILDER"),
        "tag": allowed("TAG"),
        "review": allowed("REVIEW"),
        "issues": allowed("ISSUES"),
        "lend": allowed("LEND"),
        "skypilot": allowed("SKYPILOT"),
        "callsAgent": allowed("CALLS_AGENT"),
        "faces": allowed("FACES"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Mutex, PoisonError};

    static LOCK: Mutex<()> = Mutex::new(());

    fn with_flags(pairs: &[(&str, Option<&str>)], f: impl FnOnce()) {
        let _g = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let names = [
            "LOSOS_AI_DISABLE",
            "LOSOS_AI_OFFICE",
            "LOSOS_AI_ASSISTANT",
            "LOSOS_AI_BUILDER",
            "LOSOS_AI_TAG",
            "LOSOS_AI_REVIEW",
            "LOSOS_AI_ISSUES",
            "LOSOS_AI_LEND",
            "LOSOS_AI_SKYPILOT",
            "LOSOS_AI_CALLS_AGENT",
            "LOSOS_AI_FACES",
        ];
        let saved: Vec<(String, Option<String>)> = names
            .iter()
            .map(|n| ((*n).to_string(), std::env::var(n).ok()))
            .collect();
        for n in names {
            std::env::remove_var(n);
        }
        for (n, v) in pairs {
            match v {
                Some(v) => std::env::set_var(n, v),
                None => std::env::remove_var(n),
            }
        }
        f();
        for (n, v) in saved {
            match v {
                Some(v) => std::env::set_var(&n, v),
                None => std::env::remove_var(&n),
            }
        }
    }

    #[test]
    fn unset_flags_block_nothing() {
        with_flags(&[], || {
            assert!(!disable());
            assert!(!blocked("BUILDER"));
            assert!(!blocked("ISSUES"));
            assert!(allowed("OFFICE"));
        });
    }

    #[test]
    fn master_on_blocks_every_feature() {
        with_flags(
            &[
                ("LOSOS_AI_DISABLE", Some("1")),
                ("LOSOS_AI_OFFICE", Some("1")),
            ],
            || {
                assert!(disable());
                assert!(blocked("OFFICE"));
                assert!(blocked("ASSISTANT"));
                assert!(blocked("ISSUES"));
                assert!(blocked("REVIEW"));
                let v = view();
                assert_eq!(v["disable"], true);
                assert_eq!(v["office"], false);
                assert_eq!(v["issues"], false);
            },
        );
    }

    #[test]
    fn master_off_office_on_issues_off() {
        with_flags(
            &[
                ("LOSOS_AI_DISABLE", Some("0")),
                ("LOSOS_AI_OFFICE", Some("1")),
                ("LOSOS_AI_ASSISTANT", Some("0")),
                ("LOSOS_AI_ISSUES", Some("0")),
                ("LOSOS_AI_REVIEW", Some("0")),
            ],
            || {
                assert!(!disable());
                assert!(allowed("OFFICE"));
                assert!(blocked("ASSISTANT"));
                assert!(blocked("ISSUES"));
                assert!(blocked("REVIEW"));
                let v = view();
                assert_eq!(v["disable"], false);
                assert_eq!(v["office"], true);
                assert_eq!(v["assistant"], false);
                assert_eq!(v["issues"], false);
            },
        );
    }
}
