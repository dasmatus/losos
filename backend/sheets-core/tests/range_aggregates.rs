use losos_sheets_core::{evaluate, to_sql};

const TABLE: &str = r#"[
    {"_row": 1, "A": 1},
    {"_row": 2, "A": 2},
    {"_row": 3, "A": 3},
    {"_row": 4, "A": 10}
]"#;
const ROW: &str = r#"{"_row": 1, "A": 1}"#;
const RANGE_ERROR: &str = "a range needs SUM, AVG, MIN, MAX or COUNT";

fn eval(source: &str) -> Result<String, String> {
    evaluate(source, ROW, TABLE)
}

#[test]
fn range_aggregates_apply_the_wrapping_function() {
    assert_eq!(eval("=SUM(A1:A3)").unwrap(), "6.0");
    assert_eq!(eval("=AVG(A1:A3)").unwrap(), "2.0");
    assert_eq!(eval("=MIN(A1:A3)").unwrap(), "1.0");
    assert_eq!(eval("=MAX(A1:A3)").unwrap(), "3.0");
    assert_eq!(eval("=COUNT(A1:A3)").unwrap(), "3.0");
}

#[test]
fn count_counts_only_non_null_values() {
    let table = r#"[
        {"_row": 1, "A": 1},
        {"_row": 2, "A": null},
        {"_row": 3, "A": 3},
        {"_row": 4, "A": 10}
    ]"#;
    assert_eq!(evaluate("=COUNT(A1:A3)", ROW, table).unwrap(), "2.0");
}

#[test]
fn empty_ranges_give_identity_or_null_results() {
    assert_eq!(eval("=SUM(A7:A9)").unwrap(), "0.0");
    assert_eq!(eval("=COUNT(A7:A9)").unwrap(), "0.0");
    assert_eq!(eval("=AVG(A7:A9)").unwrap(), "null");
    assert_eq!(eval("=MIN(A7:A9)").unwrap(), "null");
    assert_eq!(eval("=MAX(A7:A9)").unwrap(), "null");
}

#[test]
fn ranges_outside_aggregates_are_rejected_in_eval_and_to_sql() {
    assert_eq!(eval("=A1:A3").unwrap_err(), RANGE_ERROR);
    assert_eq!(eval("=ABS(A1:A3)").unwrap_err(), RANGE_ERROR);
    assert_eq!(to_sql("=A1:A3", "s_42").unwrap_err(), RANGE_ERROR);
    assert_eq!(to_sql("=ABS(A1:A3)", "s_42").unwrap_err(), RANGE_ERROR);
}

#[test]
fn aggregate_range_sql_is_not_double_wrapped() {
    assert_eq!(
        to_sql("=COUNT(A1:A3)", "s_42").unwrap(),
        "(SELECT COUNT(\"A\") FROM \"s_42\" WHERE \"_row\" BETWEEN 1 AND 3)"
    );

    for function in ["COUNT", "SUM", "AVG", "MIN", "MAX"] {
        let sql = to_sql(&format!("={function}(A1:A3)"), "s_42").unwrap();
        assert_eq!(
            sql,
            format!("(SELECT {function}(\"A\") FROM \"s_42\" WHERE \"_row\" BETWEEN 1 AND 3)")
        );
        let prefix = format!("{function}(");
        let doubled = format!("{function}((SELECT");
        assert!(!sql.starts_with(prefix.as_str()));
        assert!(!sql.contains(doubled.as_str()));
    }
}
