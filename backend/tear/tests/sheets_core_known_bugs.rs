//! The sheets-core properties that fail on known bugs, each `#[ignore]`d
//! with its issue: run one with `-- --ignored <property>`. Kept apart from
//! `sheets_core.rs`, which holds the properties that pass.

use losos_sheets_core::Formula;
use serde_json::Value;
use std::cmp::Ordering;
use tear_pbt::prelude::*;

/// The fixed strings these properties use.
#[derive(Clone, Copy)]
enum Fixed {
    /// A table name `to_sql` accepts.
    SafeTable,
    /// The variable that makes this binary the deep-nesting child.
    ChildEnv,
    /// The property the child runs.
    DeepTest,
}

impl Fixed {
    fn text(self) -> &'static str {
        match self {
            Fixed::SafeTable => "s_42",
            Fixed::ChildEnv => "LOSOS_TEAR_DEEP_NESTING_CHILD",
            Fixed::DeepTest => "deeply_nested_formula_does_not_overflow_stack",
        }
    }
}

macro_rules! checked {
    ($name:literal, $gen:expr, $body:expr) => {{
        let report = property($gen, $body).check();
        println!(
            "TEAR_RUNS {} runs={} rejected={}",
            $name, report.runs, report.rejected
        );
    }};
}

fn deeply_nested_formula_source(n: usize) -> String {
    format!("={}{}{}", "(".repeat(n), "1", ")".repeat(n))
}

fn run_deeply_nested_child(n: usize) {
    let source = deeply_nested_formula_source(n);
    let handle = std::thread::Builder::new()
        .stack_size(2 * 1024 * 1024)
        .spawn(move || {
            let _ = Formula::parse(&source);
        })
        .expect("spawn 2 MiB test thread");
    handle.join().expect("deeply nested formula no panic");
}

fn run_deeply_nested_in_child_process(n: usize) -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let status = std::process::Command::new(exe)
        .arg("--exact")
        .arg(Fixed::DeepTest.text())
        .arg("--nocapture")
        .arg("--test-threads=1")
        .arg("--ignored")
        .env(Fixed::ChildEnv.text(), n.to_string())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    status.is_ok_and(|status| status.success())
}

#[tear_pbt::test]
#[ignore = "known bug: deeply nested formula overflows the stack (#1248)"]
fn deeply_nested_formula_does_not_overflow_stack() {
    if let Some(raw_n) = std::env::var_os(Fixed::ChildEnv.text()) {
        let n = raw_n.to_string_lossy().parse::<usize>().unwrap_or(1);
        run_deeply_nested_child(n);
        return;
    }
    checked!(
        "deeply_nested_formula_does_not_overflow_stack",
        gen::usize_range(1..=1_000),
        |_cx, n: usize| {
            prop_assert!(
                run_deeply_nested_in_child_process(n),
                "deeply nested formula parses or returns Err without stack overflow"
            );
        }
    );
}

#[tear_pbt::test]
#[ignore = "known bug: documented AND / OR operators are not accepted (#1249)"]
fn documented_and_or_operators_are_accepted() {
    checked!(
        "documented_and_or_operators_are_accepted",
        gen::constant("x".to_string()),
        |_cx, _s: String| {
            prop_assert!(
                Formula::parse("=1 AND 1").is_ok(),
                "documented AND operator parses"
            );
            prop_assert!(
                Formula::parse("=1 OR 1").is_ok(),
                "documented OR operator parses"
            );
        }
    );
}

#[tear_pbt::test]
#[ignore = "known bug: aggregate ranges are mis-dispatched (#1250)"]
fn aggregate_ranges_match_documented_results() {
    checked!(
        "aggregate_ranges_match_documented_results",
        gen::constant("x".to_string()),
        |_cx, _s: String| {
            let row = r#"{"_row":1,"A":1}"#;
            let table = r#"[
                {"_row":1,"A":1},
                {"_row":2,"A":2},
                {"_row":3,"A":3}
            ]"#;
            for (source, expected) in [
                ("=AVG(A1:A3)", 2.0),
                ("=MIN(A1:A3)", 1.0),
                ("=MAX(A1:A3)", 3.0),
                ("=COUNT(A1:A3)", 3.0),
            ] {
                let got =
                    Formula::evaluate(source, row, table).expect("aggregate evaluate returns Ok");
                let json: Value = serde_json::from_str(&got).expect("aggregate output is JSON");
                let actual = json.as_f64().expect("aggregate output is numeric");
                prop_assert_eq!(
                    actual.partial_cmp(&expected),
                    Some(Ordering::Equal),
                    "aggregate range gives documented result"
                );
            }
            let sql = Formula::to_sql("=COUNT(A1:A3)", Fixed::SafeTable.text())
                .expect("COUNT to_sql returns Ok");
            prop_assert!(
                !sql.contains("COUNT((SELECT COUNT("),
                "COUNT is not double-wrapped"
            );
        }
    );
}
