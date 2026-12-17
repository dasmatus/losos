use losos_sheets_core::{evaluate, parse, to_sql, Expr};

#[test]
fn parses_arithmetic_references_and_ranges() {
    assert_eq!(
        parse("=B2*1.5+SUM(A2:A9)").unwrap(),
        Expr::Binary(
            losos_sheets_core::BinaryOp::Add,
            Box::new(Expr::Binary(
                losos_sheets_core::BinaryOp::Mul,
                Box::new(Expr::Cell {
                    col: "B".into(),
                    row: Some(2)
                }),
                Box::new(Expr::Num(1.5))
            )),
            Box::new(Expr::Call(
                losos_sheets_core::Function::Sum,
                vec![Expr::Range {
                    col: "A".into(),
                    from: 2,
                    to: 9
                }]
            ))
        )
    );
}

#[test]
fn sql_is_a_single_expression_with_no_user_statements() {
    let sql = to_sql("=price*qty+IF(A2>10;\"high\";\"low\")", "s_42").unwrap();
    assert!(sql.contains("\"price\""));
    assert!(sql.contains("CASE WHEN"));
    assert!(!sql.contains(';'));
    // A quoted string may hold a semicolon, but it stays inside the literal.
    assert!(to_sql("=\"drop; table\"", "s_42")
        .unwrap()
        .contains("'drop; table'"));
    assert!(to_sql("=1; DROP TABLE s_42", "s_42").is_err());
    assert!(to_sql("=EVIL(1)", "s_42").is_err());
    assert!(to_sql("=\"c\"\"\"", "s_42").is_err());
    assert!(to_sql("=price", "s_1;--").is_err());
    assert!(to_sql("=SUM(A1:A3)", "s_42")
        .unwrap()
        .contains("BETWEEN 1 AND 3"));
}

#[test]
fn evaluates_the_same_formula_as_the_service() {
    let row = r#"{"price": 3, "qty": 4, "A": 2}"#;
    let table = r#"[{"_row": 1, "A": 1}, {"_row": 2, "A": 2}, {"_row": 3, "A": 5}]"#;
    let value = |source: &str| -> f64 { evaluate(source, row, table).unwrap().parse().unwrap() };
    assert_eq!(value("=price*qty").to_bits(), 12.0f64.to_bits());
    assert_eq!(value("=SUM(A1:A3)").to_bits(), 8.0f64.to_bits());
    assert_eq!(value("=A3").to_bits(), 5.0f64.to_bits());
    assert_eq!(
        evaluate("=UPPER(\"done\")&\"!\"", row, table).unwrap(),
        "\"DONE!\""
    );
    assert_eq!(
        evaluate("=IF(price>2;\"yes\";\"no\")", row, table).unwrap(),
        "\"yes\""
    );
    assert!(
        evaluate("=1/0", row, table).unwrap() == "null"
            || evaluate("=1/0", row, table).unwrap() == "Infinity"
    );
}
