use losos_sheets_core::{evaluate, parse, to_sql, tree_json, BinaryOp, Expr};

fn eval(source: &str) -> String {
    evaluate(source, "{}", "[]").unwrap()
}

#[test]
fn parses_and_or_case_insensitive() {
    assert!(parse("=1 AND 1").is_ok());
    assert!(parse("=1 OR 0").is_ok());
    assert!(parse("=1 and 1").is_ok());
    assert!(parse("=1 or 0").is_ok());
    assert!(parse("=TRUE AND FALSE").is_ok());
    assert!(parse("=TRUE OR FALSE").is_ok());
}

#[test]
fn or_at_root_and_binds_tighter_than_or() {
    match parse("=1 OR 0 AND 0").unwrap() {
        Expr::Binary(BinaryOp::Or, _, rhs) => assert!(
            matches!(*rhs, Expr::Binary(BinaryOp::And, _, _)),
            "right of Or is not And: {rhs:?}"
        ),
        other => panic!("root is not Or: {other:?}"),
    }

    let tree: serde_json::Value =
        serde_json::from_str(&tree_json("=1 OR 0 AND 0").unwrap()).expect("tree_json is JSON");
    assert_eq!(tree["op"], "Or");
    assert_eq!(tree["right"]["op"], "And");
}

#[test]
fn and_and_or_are_left_associative() {
    match parse("=a OR b OR c").unwrap() {
        Expr::Binary(BinaryOp::Or, lhs, _) => {
            assert!(matches!(*lhs, Expr::Binary(BinaryOp::Or, _, _)));
        }
        other => panic!("root is not Or: {other:?}"),
    }

    match parse("=a AND b AND c").unwrap() {
        Expr::Binary(BinaryOp::And, lhs, _) => {
            assert!(matches!(*lhs, Expr::Binary(BinaryOp::And, _, _)));
        }
        other => panic!("root is not And: {other:?}"),
    }
}

#[test]
fn comparison_binds_tighter_than_and_or() {
    assert_eq!(eval("=1 < 2 AND 3 > 2"), "true");
    match parse("=1 < 2 AND 3 > 2").unwrap() {
        Expr::Binary(BinaryOp::And, lhs, rhs) => {
            assert!(matches!(*lhs, Expr::Binary(BinaryOp::Lt, _, _)));
            assert!(matches!(*rhs, Expr::Binary(BinaryOp::Gt, _, _)));
        }
        other => panic!("root is not And: {other:?}"),
    }
}

#[test]
fn not_keeps_its_unary_binding() {
    match parse("=NOT a AND b").unwrap() {
        Expr::Binary(BinaryOp::And, lhs, _) => {
            assert!(matches!(
                *lhs,
                Expr::Unary(losos_sheets_core::UnaryOp::Not, _)
            ));
        }
        other => panic!("root is not And: {other:?}"),
    }
    assert_eq!(eval("=NOT 1 AND 0"), "false");
    assert_eq!(eval("=NOT (1 AND 0)"), "true");
}

#[test]
fn evaluates_and_or() {
    assert_eq!(eval("=1 AND 1"), "true");
    assert_eq!(eval("=1 AND 0"), "false");
    assert_eq!(eval("=0 OR 1"), "true");
    assert_eq!(eval("=0 OR 0"), "false");
    assert_eq!(eval("=(1 OR 0) AND 0"), "false");
    assert_eq!(eval("=(1 OR 0) AND 1"), "true");
    assert_eq!(eval("=1 OR 0 AND 0"), "true");
    assert_eq!(eval("=1 OR 0 OR 0"), "true");
}

#[test]
fn arguments_and_parentheses_accept_and_or() {
    assert!(parse("=IF(a AND b, 1, 2)").is_ok());
    assert!(parse("=(1 OR 0) AND 1").is_ok());
    assert_eq!(eval("=IF(1 AND 0, 1, 2)"), "2.0");
    assert_eq!(
        eval("=IF(1 AND 0, 1, 2)"),
        serde_json::to_string(&2.0_f64).unwrap()
    );
    assert_eq!(eval("=(1 OR 0) AND 1"), "true");
}

#[test]
fn sql_nests_and_or_with_parentheses() {
    assert_eq!(
        to_sql("=a AND b OR c", "s_1").unwrap(),
        "((\"a\" AND \"b\") OR \"c\")"
    );
    assert_eq!(
        to_sql("=a OR b AND c", "s_1").unwrap(),
        "(\"a\" OR (\"b\" AND \"c\"))"
    );
    assert_eq!(
        to_sql("=a AND b OR c AND d", "s_1").unwrap(),
        "((\"a\" AND \"b\") OR (\"c\" AND \"d\"))"
    );
}

#[test]
fn and_or_identifiers_are_rejected() {
    assert!(parse("=AND").is_err());
    assert!(parse("=OR").is_err());
    assert!(parse("=and").is_err());
    assert!(parse("=or").is_err());
    assert!(parse("=1 AND").is_err());
    assert!(parse("=1 OR").is_err());
    assert!(parse("=1 AND OR 0").is_err());
    assert!(parse("=1 OR AND 0").is_err());
    let err = parse("=AND").unwrap_err();
    assert!(err.contains("unexpected"), "unclear error: {err}");
}
