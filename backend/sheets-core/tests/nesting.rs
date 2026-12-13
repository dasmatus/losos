use losos_sheets_core::{evaluate, parse, to_sql, tree_json};

fn on_small_stack<T>(f: impl FnOnce() -> T + Send + 'static) -> T
where
    T: Send + 'static,
{
    std::thread::Builder::new()
        .stack_size(2 * 1024 * 1024)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap()
}

fn assert_too_deeply<T>(result: Result<T, String>) {
    match result {
        Ok(_) => panic!("expected formula is nested too deeply"),
        Err(e) => assert!(e.contains("too deeply"), "unexpected error: {e}"),
    }
}

fn assert_everything_too_deeply(source: &str) {
    assert_too_deeply(parse(source));
    assert_too_deeply(to_sql(source, "s_1"));
    assert_too_deeply(evaluate(source, "{}", "[]"));
    assert_too_deeply(tree_json(source));
}

fn assert_too_many_operations<T>(result: Result<T, String>) {
    match result {
        Ok(_) => panic!("expected formula has too many operations"),
        Err(e) => assert!(e.contains("too many"), "unexpected error: {e}"),
    }
}

fn assert_everything_too_many(source: &str) {
    assert_too_many_operations(parse(source));
    assert_too_many_operations(to_sql(source, "s_1"));
    assert_too_many_operations(evaluate(source, "{}", "[]"));
    assert_too_many_operations(tree_json(source));
}

fn flat_chain(terms: usize, op: &str) -> String {
    let mut source = String::from("=1");
    for _ in 1..terms {
        source.push_str(op);
        source.push('1');
    }
    source
}

fn nested_parens(depth: usize) -> String {
    let mut source = String::from("=");
    source.push_str(&"(".repeat(depth));
    source.push('1');
    source.push_str(&")".repeat(depth));
    source
}

#[test]
fn nested_parentheses_289_are_rejected_everywhere() {
    on_small_stack(|| {
        let source = nested_parens(289);
        assert_everything_too_deeply(&source);
    });
}

#[test]
fn nested_parentheses_10000_are_rejected_without_stack_overflow() {
    on_small_stack(|| {
        let source = nested_parens(10000);
        assert_everything_too_deeply(&source);
    });
}

#[test]
fn five_thousand_leading_minus_signs_are_rejected() {
    on_small_stack(|| {
        let source = format!("={}1", "-".repeat(5000));
        assert_everything_too_deeply(&source);
    });
}

#[test]
fn five_thousand_not_prefixes_are_rejected() {
    on_small_stack(|| {
        let source = format!("={}TRUE", "NOT ".repeat(5000));
        assert_everything_too_deeply(&source);
    });
}

#[test]
fn five_thousand_power_chains_are_rejected() {
    on_small_stack(|| {
        let source = format!("={}1", "1^".repeat(5000));
        assert_everything_too_deeply(&source);
    });
}

#[test]
fn five_thousand_nested_sum_calls_are_rejected() {
    on_small_stack(|| {
        let source = format!("={}1{}", "SUM(".repeat(5000), ")".repeat(5000));
        assert_everything_too_deeply(&source);
    });
}

#[test]
fn flat_plus_chains_with_100000_terms_are_rejected_without_stack_overflow() {
    on_small_stack(|| {
        let source = flat_chain(100000, "+");
        assert_everything_too_many(&source);
    });
}

#[test]
fn flat_mul_chains_with_5000_terms_are_rejected() {
    on_small_stack(|| {
        let source = flat_chain(5000, "*");
        assert_everything_too_many(&source);
    });
}

#[test]
fn flat_concat_chains_with_5000_terms_are_rejected() {
    on_small_stack(|| {
        let source = flat_chain(5000, "&");
        assert_everything_too_many(&source);
    });
}

#[test]
fn flat_comparison_chains_with_5000_terms_are_rejected() {
    on_small_stack(|| {
        let source = flat_chain(5000, "<");
        assert_everything_too_many(&source);
    });
}

#[test]
fn two_hundred_term_sum_still_evaluates() {
    on_small_stack(|| {
        let source = flat_chain(200, "+");
        let value = evaluate(&source, "{}", "[]").unwrap();
        assert_eq!(value, "200.0");
    });
}

#[test]
fn thirty_nested_parentheses_still_parse_and_evaluate() {
    on_small_stack(|| {
        let source = nested_parens(30);
        parse(&source).unwrap();
        let value = evaluate(&source, "{}", "[]").unwrap();
        assert_eq!(value.parse::<f64>().unwrap(), 1.0);
    });
}
