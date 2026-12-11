use losos_sheets_core::{evaluate, parse, to_sql, tree_json};
use serde_json::Value;
use std::panic::{catch_unwind, AssertUnwindSafe};
use tear_pbt::prelude::*;

const SAFE_TABLE: &str = "s_42";

const ALLOWED_WORDS: &[&str] = &[
    "SUM", "AVG", "MIN", "MAX", "COUNT", "ABS", "ROUND", "POWER", "LENGTH", "UPPER", "LOWER",
    "COALESCE", "SELECT", "FROM", "WHERE", "LIMIT", "BETWEEN", "AND", "OR", "NOT", "CASE", "WHEN",
    "THEN", "ELSE", "END",
];

const FUNCTION_NAMES: &[&str] = &[
    "SUM", "AVG", "AVERAGE", "MIN", "MAX", "COUNT", "ABS", "ROUND", "POWER", "LEN", "LENGTH",
    "UPPER", "LOWER", "COALESCE", "IF", "sum", "if", "upper",
];

macro_rules! checked {
    ($name:literal, $gen:expr, $body:expr) => {{
        let report = property($gen, $body).check();
        println!(
            "TEAR_RUNS {} runs={} rejected={}",
            $name, report.runs, report.rejected
        );
    }};
}

macro_rules! no_panic {
    ($name:literal, $body:expr) => {{
        let result = catch_unwind(AssertUnwindSafe(|| {
            let _ = $body;
        }));
        match result {
            Ok(()) => {}
            Err(payload) => {
                let msg = panic_message(&*payload);
                prop_assert!(false, $name);
                let _ = msg;
            }
        }
    }};
}

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "non-string panic payload".to_string()
    }
}

fn token_alphabet() -> Vec<char> {
    let mut chars: Vec<char> = Vec::new();
    for c in '0'..='9' {
        chars.push(c);
    }
    for c in 'a'..='z' {
        chars.push(c);
    }
    for c in 'A'..='Z' {
        chars.push(c);
    }
    for c in [
        '+', '-', '*', '/', '%', '^', '&', '(', ')', '[', ']', ',', ';', ':', '\'', '"', '\\', '.',
        '=', '<', '>', '!', '_', ' ', '\t', '\n', '\r', ';', '?', '@', '#', '$', '`', '~', '{',
        '}', '|', 'é', '中', '🦀', '\0',
    ] {
        chars.push(c);
    }
    chars
}

fn pool(values: &[&str]) -> Gen<String> {
    let owned: Vec<String> = values.iter().map(|s| (*s).to_string()).collect();
    gen::constant_from(owned)
}

fn arbitrary_source() -> Gen<String> {
    gen::one_of([
        gen::string().max_len(32),
        gen::string().max_len(256),
        token_source(),
        adversarial_source(),
    ])
}

fn token_source() -> Gen<String> {
    let char_gen = gen::constant_from(token_alphabet());
    let soup = gen::string_of(char_gen, 0..=32);
    let fragments = pool(&[
        "",
        "(",
        ")",
        "(",
        ")",
        ",",
        ";",
        ":",
        "'",
        "\"",
        "\\",
        "+",
        "-",
        "*",
        "/",
        "%",
        "^",
        "&",
        "=",
        "<",
        ">",
        "<=",
        ">=",
        "<>",
        "!=",
        "!",
        "[",
        "]",
        ".",
        "_",
        "1",
        "2",
        "3",
        "0",
        "10",
        "99",
        "1.5",
        "1e308",
        "-0",
        "huge",
        "A",
        "A1",
        "A1",
        "A2",
        "A3",
        "A1:A3",
        "B2",
        "price",
        "Qty",
        "SUM",
        "SUM(",
        "IF(",
        "COALESCE(",
        "NOT",
        "AND",
        "OR",
        "TRUE",
        "FALSE",
        "LENGTH",
        "UPPER",
        "LOWER",
        "ROUND",
        "POWER",
        "AVG",
        "AVERAGE",
        "COUNT",
        "MIN",
        "MAX",
        "ABS",
        "é",
        "中",
        "🦀",
        "\0",
        "\n",
        " ",
        "\t",
    ]);
    let fns = gen::constant_from(
        FUNCTION_NAMES
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>(),
    );
    gen::one_of([
        soup,
        gen::vec(fragments, 0..=8).map(|parts| parts.concat()),
        fns,
    ])
}

fn adversarial_contents() -> Vec<String> {
    vec![
        "'".to_string(),
        "\"".to_string(),
        "\\".to_string(),
        ";".to_string(),
        "--".to_string(),
        "/*".to_string(),
        "*/".to_string(),
        "\0".to_string(),
        "\n".to_string(),
        "\r".to_string(),
        "\t".to_string(),
        "é".to_string(),
        "中".to_string(),
        "🦀".to_string(),
        "' OR 1=1 --".to_string(),
        "'; DROP TABLE s_42; --".to_string(),
        "\"; DROP TABLE s_42; --".to_string(),
        "/* */".to_string(),
        "1; DROP TABLE s_42".to_string(),
        "a\nb".to_string(),
        "a\0b".to_string(),
        "''".to_string(),
        "a b".to_string(),
        "SELECT".to_string(),
    ]
}

fn render_source_string(content: &str) -> Option<String> {
    if !content.contains('\'') {
        Some(format!("'{content}'"))
    } else if !content.contains('"') {
        Some(format!("\"{content}\""))
    } else {
        None
    }
}

fn render_source_string_required(content: &str) -> String {
    render_source_string(content).unwrap_or_default()
}

fn adversarial_source() -> Gen<String> {
    let mut formulas: Vec<String> = Vec::new();
    for content in adversarial_contents() {
        if let Some(rendered) = render_source_string(&content) {
            formulas.push(format!("={rendered}"));
        }
    }
    for injection in [
        "=1; DROP TABLE s_42",
        "=1;DROP TABLE s_42",
        "=1; DROP TABLE s_42; --",
        "=1 -- comment",
        "=1 -- comment\nOR 1=1",
        "=1 /* comment */",
        "=1/*x*/",
        "=1/*x*/+1",
        "=1 OR 1=1",
        "=1 AND 1=1",
        "=1 UNION SELECT",
        "=price OR 1=1",
        "=price; DROP TABLE s_42",
        "=price;DROP TABLE s_42",
        "=price OR price=1",
        "=A1 OR A1=1",
        "=A1; DROP TABLE s_42",
        "=A1/*x*/",
        "=A1--x",
        "=\"c\"\"\"",
        "=\"c\"\" OR 1=1",
        "=EVIL(1)",
        "=EVIL(\"x\")",
        "=SUM(A1:A3); DROP TABLE s_42",
        "=SUM(A1:A3);DROP TABLE s_42",
        "=SUM(A1:A3) OR 1=1",
        "=SUM(A1;DROP TABLE s_42)",
        "=IF(1;DROP TABLE s_42;2)",
        "=COALESCE(1;DROP TABLE s_42;2)",
    ] {
        formulas.push(injection.to_string());
    }
    for col in [
        "A1", "A", "_", "_row", "price", "Qty", "SELECT", "FROM", "WHERE", "DROP", "TABLE",
        "UNION", "OR", "AND", "NULL", "SUM", "IF", "A1_", "_A1", "a1", "A1B", "A1B2", "A1_2",
    ] {
        formulas.push(format!("={col}"));
    }
    for col in adversarial_contents() {
        formulas.push(format!("={col}"));
        formulas.push(format!("={col}.x"));
    }
    gen::constant_from(formulas)
}

fn formula_gen() -> Gen<String> {
    gen::one_of([arbitrary_source(), adversarial_source()])
}

fn table_gen() -> Gen<String> {
    let generated = gen::string().max_len(24);
    let pinned = pool(&[
        "",
        "s_42",
        "s_1;--",
        "s_1; DROP TABLE x",
        "a b",
        "a;",
        "a'",
        "a\"",
        "a\\",
        "a/*",
        "a--",
        "a.b",
        "a-b",
        "a_b",
        "a1",
        "A1",
        "_",
        "_row",
        "x",
        "X",
        "a\nb",
        "a\0b",
        "a\r",
        "a\t",
        "a;b",
        "a:b",
        "a[",
        "a]",
        "a(",
        "a)",
        "a,",
        "a.",
        "é",
        "中",
        "🦀",
        "SELECT",
        "FROM",
        "DROP",
        "TABLE",
        "UNION",
        "\"s_42\"",
        "'s_42'",
        "s_42.",
        "s_42;",
        "s_42--",
        "s_42/*",
        " s_42",
        "s_42 ",
        "s_42\0",
    ]);
    gen::one_of([generated, pinned])
}

fn row_json_gen() -> Gen<String> {
    let arbitrary = gen::string().max_len(64);
    let pinned = pool(&[
        "",
        " ",
        "{",
        "}",
        "[",
        "]",
        "null",
        "true",
        "false",
        "1",
        "\"x\"",
        "[]",
        "{}",
        "{\"A\":1}",
        "{\"A\":1,}",
        "{\"A\":1}x",
        "{\"A\":1,\"A\":2}",
        "{\"A\":1,\"a\":2}",
        "{\"A\":NaN}",
        "{\"A\":Infinity}",
        "{\"A\":1e9999}",
        "{\"A\":1e308}",
        "{\"A\":-0}",
        "{\"A\":\"inf\"}",
        "{\"A\":\"NaN\"}",
        "{\"A\":\"1\"}",
        "{\"A\":\"x\"}",
        "{\"A\":null}",
        "{\"A\":[]}",
        "{\"A\":{}}",
        "{\"_row\":1,\"A\":2}",
        "{\"_row\":-1}",
        "{\"_row\":1e308}",
        "{\"_row\":\"1\"}",
        "{\"_row\":1,\"A\":\"x\"}",
        "{\"\\u0000\":1}",
        "a\0b",
        "\0",
    ]);
    gen::one_of([arbitrary, pinned])
}

fn pinned_source_inputs() -> Vec<String> {
    let huge_int = "9".repeat(10_000);
    let huge_int_neg = format!("-{}", "9".repeat(10_000));
    let long_digits = "1".repeat(10_000);
    let long_zeros = "0".repeat(10_000);
    let long_frac = format!("0.{}1", "0".repeat(10_000));
    let long_string_content = "x".repeat(10_000);
    let long_string = render_source_string(&long_string_content).unwrap_or_default();
    let adversarial = adversarial_contents()
        .iter()
        .filter_map(|c| render_source_string(c).map(|lit| format!("={lit}")))
        .collect::<Vec<_>>();
    let mut inputs = vec![
        "".to_string(),
        "=".to_string(),
        " ".to_string(),
        "\0".to_string(),
        "=\0".to_string(),
        "=1".to_string(),
        "1".to_string(),
        "=1.".to_string(),
        "=.".to_string(),
        "=.1".to_string(),
        "=1.2.3".to_string(),
        "=1e308".to_string(),
        "=1E308".to_string(),
        "=1e9999".to_string(),
        "=1e-9999".to_string(),
        "1e308".to_string(),
        "=1e309".to_string(),
        "=-0".to_string(),
        "=-0.0".to_string(),
        "=+0".to_string(),
        "=-0.".to_string(),
        "=-(0)".to_string(),
        "=-(1/0)".to_string(),
        "=1/0".to_string(),
        "=0/0".to_string(),
        "=-1/0".to_string(),
        "=1%0".to_string(),
        "=1^1e308".to_string(),
        format!("={huge_int}"),
        format!("={huge_int_neg}"),
        format!("={long_digits}"),
        format!("={long_zeros}"),
        format!("={long_frac}"),
        format!("={long_string}"),
        format!("={}", render_source_string_required("é")),
        format!("={}", render_source_string_required("中")),
        format!("={}", render_source_string_required("🦀")),
        format!("={}", render_source_string_required("a\0b")),
        format!("={}", render_source_string_required("a\nb")),
        format!("={}", render_source_string_required("a\r\nb")),
        format!("={}", render_source_string_required("a'b")),
        "=\"a'b\"".to_string(),
        format!("={}", render_source_string_required("a\"b")),
        "=A1".to_string(),
        "=A1:A3".to_string(),
        "=SUM(A1:A3)".to_string(),
        "=ABS(A1:A3)".to_string(),
        "=COUNT(A1:A3)".to_string(),
        "=AVG(A1:A3)".to_string(),
        "=MIN(A1:A3)".to_string(),
        "=MAX(A1:A3)".to_string(),
        "=A999999999999999999999999".to_string(),
        "=A999999999999999999999999:A1".to_string(),
        "=A1:A999999999999999999999999".to_string(),
        "=A0".to_string(),
        "=A01".to_string(),
        "=A1B".to_string(),
        "=1A".to_string(),
        format!("={}", "x".repeat(10_000)),
        "=1+".to_string(),
        "=1+1".to_string(),
        "=1 + 1".to_string(),
        "=IF(1;2;3)".to_string(),
        "=IF(1,2,3)".to_string(),
        "=SUM(1;2)".to_string(),
        "=COALESCE(1;2)".to_string(),
        "=COALESCE(1;2;3;4;5;6;7;8;9)".to_string(),
        "=1 AND 1".to_string(),
        "=1 OR 1".to_string(),
        "=NOT 1".to_string(),
        "=TRUE".to_string(),
        "=FALSE".to_string(),
    ];
    inputs.extend(adversarial);
    inputs
}

#[derive(Clone, Debug)]
enum NumExpr {
    Int(i32),
    Add(Box<NumExpr>, Box<NumExpr>),
    Sub(Box<NumExpr>, Box<NumExpr>),
    Mul(Box<NumExpr>, Box<NumExpr>),
    Div(Box<NumExpr>, Box<NumExpr>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CmpOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl CmpOp {
    fn render(self) -> &'static str {
        match self {
            Self::Eq => "=",
            Self::Ne => "<>",
            Self::Lt => "<",
            Self::Le => "<=",
            Self::Gt => ">",
            Self::Ge => ">=",
        }
    }

    fn apply(self, a: f64, b: f64) -> bool {
        match self {
            Self::Eq => a == b,
            Self::Ne => a != b,
            Self::Lt => a < b,
            Self::Le => a <= b,
            Self::Gt => a > b,
            Self::Ge => a >= b,
        }
    }
}

#[derive(Clone, Debug)]
struct CmpExpr {
    left: NumExpr,
    op: CmpOp,
    right: NumExpr,
}

fn render_num(e: &NumExpr) -> String {
    match e {
        NumExpr::Int(n) => n.to_string(),
        NumExpr::Add(a, b) => format!("({} + {})", render_num(a), render_num(b)),
        NumExpr::Sub(a, b) => format!("({} - {})", render_num(a), render_num(b)),
        NumExpr::Mul(a, b) => format!("({} * {})", render_num(a), render_num(b)),
        NumExpr::Div(a, b) => format!("({} / {})", render_num(a), render_num(b)),
    }
}

fn ref_num(e: &NumExpr) -> f64 {
    match e {
        NumExpr::Int(n) => f64::from(*n),
        NumExpr::Add(a, b) => ref_num(a) + ref_num(b),
        NumExpr::Sub(a, b) => ref_num(a) - ref_num(b),
        NumExpr::Mul(a, b) => ref_num(a) * ref_num(b),
        NumExpr::Div(a, b) => ref_num(a) / ref_num(b),
    }
}

fn num_expr() -> Gen<NumExpr> {
    gen::recursive_with_depth(gen::i32_range(-5..=5).map(NumExpr::Int), 3, |g| {
        let make = |op: fn(Box<NumExpr>, Box<NumExpr>) -> NumExpr| {
            gen::tuple((g.clone(), g.clone())).map(move |(a, b)| op(Box::new(a), Box::new(b)))
        };
        gen::one_of([
            make(NumExpr::Add),
            make(NumExpr::Sub),
            make(NumExpr::Mul),
            make(NumExpr::Div),
        ])
    })
}

fn cmp_expr() -> Gen<CmpExpr> {
    let ops = gen::constant_from(vec![
        CmpOp::Eq,
        CmpOp::Ne,
        CmpOp::Lt,
        CmpOp::Le,
        CmpOp::Gt,
        CmpOp::Ge,
    ]);
    gen::tuple((num_expr(), ops, num_expr())).map(|(left, op, right)| CmpExpr { left, op, right })
}

fn render_cmp(e: &CmpExpr) -> String {
    format!(
        "({} {} {})",
        render_num(&e.left),
        e.op.render(),
        render_num(&e.right)
    )
}

fn ref_cmp(e: &CmpExpr) -> bool {
    e.op.apply(ref_num(&e.left), ref_num(&e.right))
}

fn ref_num_checked(e: &NumExpr) -> Option<f64> {
    match e {
        NumExpr::Int(n) => Some(f64::from(*n)),
        NumExpr::Add(a, b) => {
            let x = ref_num_checked(a)?;
            let y = ref_num_checked(b)?;
            let n = x + y;
            if n.is_finite() {
                Some(n)
            } else {
                None
            }
        }
        NumExpr::Sub(a, b) => {
            let x = ref_num_checked(a)?;
            let y = ref_num_checked(b)?;
            let n = x - y;
            if n.is_finite() {
                Some(n)
            } else {
                None
            }
        }
        NumExpr::Mul(a, b) => {
            let x = ref_num_checked(a)?;
            let y = ref_num_checked(b)?;
            let n = x * y;
            if n.is_finite() {
                Some(n)
            } else {
                None
            }
        }
        NumExpr::Div(a, b) => {
            let x = ref_num_checked(a)?;
            let y = ref_num_checked(b)?;
            let n = x / y;
            if n.is_finite() {
                Some(n)
            } else {
                None
            }
        }
    }
}

fn check_num_case(e: &NumExpr) {
    if ref_num_checked(e).is_none() {
        return;
    }
    let source = format!("={}", render_num(e));
    let got = evaluate(&source, "{}", "[]").expect("evaluate numeric expression returns Ok");
    let expected = ref_num(e);
    let json: Value = serde_json::from_str(&got).expect("numeric evaluate output is JSON");
    match json {
        Value::Number(n) => {
            let actual = n.as_f64().expect("numeric evaluate output is an f64");
            prop_assert!(
                actual.is_finite(),
                "numeric expression output has no inf or NaN leak"
            );
            prop_assert!(
                actual == expected,
                "numeric expression agrees with plain Rust arithmetic"
            );
        }
        Value::Null => {
            prop_assert!(
                !expected.is_finite(),
                "numeric expression Null only when Rust result is not finite"
            );
        }
        other => {
            let _ = other;
            prop_assert!(false, "numeric expression output is number or Null");
        }
    }
}

fn check_cmp_case(e: &CmpExpr) {
    if ref_num_checked(&e.left).is_none() || ref_num_checked(&e.right).is_none() {
        return;
    }
    let source = format!("={}", render_cmp(e));
    let got = evaluate(&source, "{}", "[]").expect("evaluate comparison returns Ok");
    let expected = ref_cmp(e);
    let json: Value = serde_json::from_str(&got).expect("comparison evaluate output is JSON");
    match json {
        Value::Bool(actual) => {
            prop_assert!(
                actual == expected,
                "comparison agrees with plain Rust arithmetic"
            );
        }
        other => {
            let _ = other;
            prop_assert!(false, "comparison output is a bool");
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum STok {
    Word(String),
    Str(String),
    Ident(String),
    Number(String),
    Op(String),
    Punct(char),
}

fn scan_sql(src: &str) -> Result<Vec<STok>, String> {
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0usize;
    let mut out = Vec::new();
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c == ';' {
            return Err(format!("semicolon at {i}"));
        }
        if c == '-' && chars.get(i + 1) == Some(&'-') {
            return Err(format!("line comment at {i}"));
        }
        if c == '/' && chars.get(i + 1) == Some(&'*') {
            return Err(format!("block comment at {i}"));
        }
        if c == '\'' {
            i += 1;
            let mut content = String::new();
            loop {
                match chars.get(i) {
                    None => return Err("unterminated string literal".to_string()),
                    Some(&'\'') => {
                        if chars.get(i + 1) == Some(&'\'') {
                            content.push('\'');
                            i += 2;
                        } else {
                            i += 1;
                            break;
                        }
                    }
                    Some(&ch) => {
                        content.push(ch);
                        i += 1;
                    }
                }
            }
            out.push(STok::Str(content));
            continue;
        }
        if c == '"' {
            i += 1;
            let mut name = String::new();
            loop {
                match chars.get(i) {
                    None => return Err("unterminated quoted identifier".to_string()),
                    Some(&'"') => {
                        i += 1;
                        break;
                    }
                    Some(&ch) => {
                        name.push(ch);
                        i += 1;
                    }
                }
            }
            out.push(STok::Ident(name));
            continue;
        }
        if c.is_ascii_digit() {
            let start = i;
            let mut seen_dot = false;
            while i < chars.len() {
                let ch = chars[i];
                if ch.is_ascii_digit() {
                    i += 1;
                } else if ch == '.' && !seen_dot {
                    seen_dot = true;
                    i += 1;
                } else {
                    break;
                }
            }
            let text: String = chars[start..i].iter().collect();
            out.push(STok::Number(text));
            continue;
        }
        if c == '.' && chars.get(i + 1).is_some_and(|n| n.is_ascii_digit()) {
            let start = i;
            i += 1;
            let mut seen_dot = true;
            while i < chars.len() {
                let ch = chars[i];
                if ch.is_ascii_digit() {
                    i += 1;
                } else if ch == '.' && !seen_dot {
                    seen_dot = true;
                    i += 1;
                } else {
                    break;
                }
            }
            let text: String = chars[start..i].iter().collect();
            out.push(STok::Number(text));
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            i += 1;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let text: String = chars[start..i].iter().collect();
            out.push(STok::Word(text));
            continue;
        }
        let two: String = chars[i..(i + 2).min(chars.len())].iter().collect();
        match two.as_str() {
            "<=" | ">=" | "<>" | "!=" | "||" => {
                i += 2;
                out.push(STok::Op(two));
                continue;
            }
            _ => {}
        }
        match c {
            '(' | ')' | ',' => {
                i += 1;
                out.push(STok::Punct(c));
            }
            '+' | '-' | '*' | '/' | '%' | '^' | '=' | '<' | '>' => {
                i += 1;
                out.push(STok::Op(c.to_string()));
            }
            _ => return Err(format!("unexpected character {c:?} at {i}")),
        }
    }
    Ok(out)
}

fn ident_ok(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn sql_safety_errors(sql: &str, table: &str) -> Vec<String> {
    let mut errors = Vec::new();
    match scan_sql(sql) {
        Ok(toks) => {
            for t in &toks {
                match t {
                    STok::Word(w) => {
                        if !ALLOWED_WORDS.contains(&w.as_str()) {
                            errors.push(format!("unquoted word {w:?}"));
                        }
                    }
                    STok::Ident(name)
                        if !ident_ok(name)
                            && !ALLOWED_WORDS.contains(&name.as_str())
                            && name != table =>
                    {
                        errors.push(format!("bad quoted identifier {name:?}"));
                    }
                    _ => {}
                }
            }
        }
        Err(e) => errors.push(e),
    }
    errors
}

fn check_sql_safety(sql: &str, table: &str) -> Result<(), String> {
    let errors = sql_safety_errors(sql, table);
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}

#[tear_pbt::test]
fn parse_never_panics_on_arbitrary_strings() {
    checked!(
        "parse_never_panics_on_arbitrary_strings",
        arbitrary_source(),
        |_cx, source: String| no_panic!("parse arbitrary string no panic", parse(&source))
    );
}

#[tear_pbt::test]
fn to_sql_never_panics_on_arbitrary_strings() {
    checked!(
        "to_sql_never_panics_on_arbitrary_strings",
        arbitrary_source(),
        |_cx, source: String| no_panic!(
            "to_sql arbitrary string no panic",
            to_sql(&source, SAFE_TABLE)
        )
    );
}

#[tear_pbt::test]
fn evaluate_never_panics_on_arbitrary_strings() {
    checked!(
        "evaluate_never_panics_on_arbitrary_strings",
        arbitrary_source(),
        |_cx, source: String| no_panic!(
            "evaluate arbitrary string no panic",
            evaluate(&source, "{}", "[]")
        )
    );
}

#[tear_pbt::test]
fn tree_json_never_panics_on_arbitrary_strings() {
    checked!(
        "tree_json_never_panics_on_arbitrary_strings",
        arbitrary_source(),
        |_cx, source: String| no_panic!("tree_json arbitrary string no panic", tree_json(&source))
    );
}

#[tear_pbt::test]
fn all_entrypoints_never_panic_on_token_alphabet_strings() {
    checked!(
        "all_entrypoints_never_panic_on_token_alphabet_strings",
        token_source(),
        |_cx, source: String| {
            no_panic!("parse token alphabet no panic", parse(&source));
            no_panic!(
                "to_sql token alphabet no panic",
                to_sql(&source, SAFE_TABLE)
            );
            no_panic!(
                "evaluate token alphabet no panic",
                evaluate(&source, "{}", "[]")
            );
            no_panic!("tree_json token alphabet no panic", tree_json(&source));
        }
    );
}

#[tear_pbt::test]
fn all_entrypoints_never_panic_on_pinned_adversarial_and_long_inputs() {
    checked!(
        "all_entrypoints_never_panic_on_pinned_adversarial_and_long_inputs",
        gen::constant_from(pinned_source_inputs()),
        |_cx, source: String| {
            no_panic!("parse pinned adversarial no panic", parse(&source));
            no_panic!(
                "to_sql pinned adversarial no panic",
                to_sql(&source, SAFE_TABLE)
            );
            no_panic!(
                "evaluate pinned adversarial no panic",
                evaluate(&source, "{}", "[]")
            );
            no_panic!("tree_json pinned adversarial no panic", tree_json(&source));
        }
    );
}

#[tear_pbt::test]
fn all_entrypoints_never_panic_on_generated_adversarial_source() {
    checked!(
        "all_entrypoints_never_panic_on_generated_adversarial_source",
        adversarial_source(),
        |_cx, source: String| {
            no_panic!("parse generated adversarial no panic", parse(&source));
            no_panic!(
                "to_sql generated adversarial no panic",
                to_sql(&source, SAFE_TABLE)
            );
            no_panic!(
                "evaluate generated adversarial no panic",
                evaluate(&source, "{}", "[]")
            );
            no_panic!(
                "tree_json generated adversarial no panic",
                tree_json(&source)
            );
        }
    );
}

#[tear_pbt::test]
fn evaluate_never_panics_on_arbitrary_row_json() {
    checked!(
        "evaluate_never_panics_on_arbitrary_row_json",
        row_json_gen(),
        |_cx, row: String| no_panic!(
            "evaluate arbitrary row json no panic",
            evaluate("=1 + A1 + A2 + A1", &row, "[]")
        )
    );
}

#[tear_pbt::test]
fn evaluate_never_panics_on_arbitrary_source_and_row_json() {
    checked!(
        "evaluate_never_panics_on_arbitrary_source_and_row_json",
        gen::tuple((arbitrary_source(), row_json_gen())),
        |_cx, (source, row): (String, String)| no_panic!(
            "evaluate arbitrary source and row no panic",
            evaluate(&source, &row, "[]")
        )
    );
}

#[tear_pbt::test]
fn evaluate_never_panics_on_arbitrary_table_json() {
    checked!(
        "evaluate_never_panics_on_arbitrary_table_json",
        row_json_gen(),
        |_cx, table: String| no_panic!(
            "evaluate arbitrary table json no panic",
            evaluate("=A1 + A2 + COUNT(A1:A3)", "{}", &table)
        )
    );
}

#[tear_pbt::test]
fn sql_safety_for_all_ok_outputs() {
    checked!(
        "sql_safety_for_all_ok_outputs",
        gen::tuple((formula_gen(), table_gen())),
        |_cx, (source, table): (String, String)| {
            let result = catch_unwind(AssertUnwindSafe(|| to_sql(&source, &table)));
            let result = match result {
                Ok(r) => r,
                Err(payload) => {
                    let _ = panic_message(&*payload);
                    prop_assert!(false, "sql safety to_sql no panic");
                    return;
                }
            };
            if let Ok(sql) = result {
                let safety = check_sql_safety(&sql, &table);
                prop_assert!(safety.is_ok(), "sql safety for all ok outputs violated");
                let details = safety.err().unwrap_or_default();
                let _ = details;
            }
        }
    );
}

#[tear_pbt::test]
fn sql_safety_details_for_all_ok_outputs() {
    checked!(
        "sql_safety_details_for_all_ok_outputs",
        gen::tuple((formula_gen(), table_gen())),
        |_cx, (source, table): (String, String)| {
            if let Ok(sql) = to_sql(&source, &table) {
                let errors = sql_safety_errors(&sql, &table);
                prop_assert!(
                    !sql_outside_strings_contains(&sql, ";"),
                    "sql no semicolon outside string"
                );
                prop_assert!(
                    !sql_outside_strings_contains(&sql, "--"),
                    "sql no line comment outside string"
                );
                prop_assert!(
                    !sql_outside_strings_contains(&sql, "/*"),
                    "sql no block comment outside string"
                );
                prop_assert!(
                    !errors.iter().any(|e| e.contains("unquoted word")),
                    "sql no unquoted keyword outside allowlist"
                );
                prop_assert!(
                    !errors.iter().any(|e| e.contains("unterminated string")),
                    "sql string literal quotes doubled"
                );
                prop_assert!(errors.is_empty(), "sql safety details for all ok outputs");
            }
        }
    );
}

fn sql_outside_strings_contains(sql: &str, needle: &str) -> bool {
    let chars: Vec<char> = sql.chars().collect();
    let needle_chars: Vec<char> = needle.chars().collect();
    let mut i = 0usize;
    let mut in_string = false;
    while i < chars.len() {
        if in_string {
            if chars[i] == '\'' {
                if chars.get(i + 1) == Some(&'\'') {
                    i += 2;
                } else {
                    in_string = false;
                    i += 1;
                }
            } else {
                i += 1;
            }
            continue;
        }
        if chars[i] == '\'' {
            in_string = true;
            i += 1;
            continue;
        }
        if i + needle_chars.len() <= chars.len()
            && chars[i..i + needle_chars.len()] == needle_chars[..]
        {
            return true;
        }
        i += 1;
    }
    false
}

#[tear_pbt::test]
fn adversarial_string_literals_roundtrip() {
    checked!(
        "adversarial_string_literals_roundtrip",
        gen::constant_from(
            adversarial_contents()
                .iter()
                .filter_map(|c| render_source_string(c).map(|lit| (c.clone(), format!("={lit}"))))
                .collect::<Vec<_>>(),
        ),
        |_cx, (content, source): (String, String)| {
            let sql =
                to_sql(&source, SAFE_TABLE).expect("adversarial string literal to_sql returns Ok");
            let toks = scan_sql(&sql).expect("adversarial string emitted SQL tokenises");
            let strings: Vec<&String> = toks
                .iter()
                .filter_map(|t| match t {
                    STok::Str(s) => Some(s),
                    _ => None,
                })
                .collect();
            prop_assert_eq!(
                strings.len(),
                1,
                "adversarial string literal one emitted string"
            );
            if let Some(actual) = strings.first() {
                prop_assert_eq!(
                    actual.as_str(),
                    content.as_str(),
                    "adversarial string literal reads back same literal"
                );
            }
            let scan_errors = sql_safety_errors(&sql, SAFE_TABLE);
            prop_assert!(
                scan_errors.is_empty(),
                "adversarial string literal SQL safety"
            );
        }
    );
}

#[tear_pbt::test]
fn generated_adversarial_string_literals_roundtrip() {
    let atom = pool(&[
        "'", "\"", "\\", ";", "--", "/*", "\0", "\n", "é", "中", "🦀",
    ]);
    checked!(
        "generated_adversarial_string_literals_roundtrip",
        atom,
        |_cx, atom: String| {
            let mut contents = vec![atom.clone()];
            contents.push(format!("x{atom}y"));
            contents.push(format!("{atom} OR 1=1 --"));
            for content in contents {
                if let Some(rendered) = render_source_string(&content) {
                    let source = format!("={rendered}");
                    let sql =
                        to_sql(&source, SAFE_TABLE).expect("generated string to_sql returns Ok");
                    let toks = scan_sql(&sql).expect("generated string emitted SQL tokenises");
                    let found = toks
                        .iter()
                        .any(|t| matches!(t, STok::Str(s) if s == &content));
                    prop_assert!(
                        found,
                        "generated adversarial string reads back same literal"
                    );
                    let safety = check_sql_safety(&sql, SAFE_TABLE);
                    prop_assert!(safety.is_ok(), "generated adversarial string SQL safety");
                }
            }
        }
    );
}

#[tear_pbt::test]
fn column_reference_and_table_name_safety() {
    checked!(
        "column_reference_and_table_name_safety",
        gen::tuple((formula_gen(), table_gen())),
        |_cx, (source, table): (String, String)| {
            if let Ok(sql) = to_sql(&source, &table) {
                let safety = check_sql_safety(&sql, &table);
                prop_assert!(safety.is_ok(), "column reference and table name safety");
            }
        }
    );
}

#[tear_pbt::test]
fn arbitrary_table_names_never_inject_and_are_checked() {
    checked!(
        "arbitrary_table_names_never_inject_and_are_checked",
        table_gen(),
        |_cx, table: String| {
            let source = "=price + A1 + A2 + SUM(A1:A3) + \"x\"";
            if let Ok(sql) = to_sql(source, &table) {
                let safety = check_sql_safety(&sql, &table);
                prop_assert!(safety.is_ok(), "arbitrary table name SQL safety");
                let toks = scan_sql(&sql).expect("arbitrary table emitted SQL tokenises");
                let table_idents: Vec<&String> = toks
                    .iter()
                    .filter_map(|t| match t {
                        STok::Ident(s) if s == &table => Some(s),
                        _ => None,
                    })
                    .collect();
                prop_assert!(
                    !table_idents.is_empty(),
                    "arbitrary table name emitted quoted when ok"
                );
            }
        }
    );
}

#[tear_pbt::test]
fn numeric_and_comparison_agreement_with_plain_rust_num() {
    checked!(
        "numeric_and_comparison_agreement_with_plain_rust_num",
        num_expr(),
        |_cx, e: NumExpr| check_num_case(&e)
    );
}

#[tear_pbt::test]
fn numeric_and_comparison_agreement_with_plain_rust_cmp() {
    checked!(
        "numeric_and_comparison_agreement_with_plain_rust_cmp",
        cmp_expr(),
        |_cx, e: CmpExpr| check_cmp_case(&e)
    );
}

#[tear_pbt::test]
fn numeric_edge_pinned_cases() {
    checked!(
        "numeric_edge_pinned_cases",
        gen::constant("x".to_string()),
        |_cx, _s: String| {
            let row = "{}";
            let table = "[]";
            for source in [
                "=1/0", "=-1/0", "=0/0", "=1%0", "=1+1", "=1-1", "=1*1", "=1/1",
            ] {
                let result =
                    evaluate(source, row, table).expect("numeric edge evaluate returns Ok");
                prop_assert!(
                    !result.contains("NaN") && !result.to_lowercase().contains("nan"),
                    "numeric edge no NaN string"
                );
                prop_assert!(
                    !result.to_lowercase().contains("inf"),
                    "numeric edge no inf string"
                );
                let json: Value =
                    serde_json::from_str(&result).expect("numeric edge output is JSON");
                let _ = json;
            }
        }
    );
}

#[tear_pbt::test]
fn negative_zero_and_huge_and_overflow_inputs_do_not_panic() {
    let huge_int = "9".repeat(10_000);
    let sources = vec![
        "=-0".to_string(),
        "=-0.0".to_string(),
        "=-(0)".to_string(),
        "=-(1/0)".to_string(),
        "=1e308".to_string(),
        huge_int.clone(),
        format!("={huge_int}"),
        format!("={huge_int} + 1"),
        "=999999999999999999999999999999".to_string(),
    ];
    checked!(
        "negative_zero_and_huge_and_overflow_inputs_do_not_panic",
        gen::constant_from(sources),
        |_cx, source: String| {
            no_panic!("negative zero huge overflow no panic", parse(&source));
            no_panic!(
                "negative zero huge overflow to_sql no panic",
                to_sql(&source, SAFE_TABLE)
            );
            no_panic!(
                "negative zero huge overflow evaluate no panic",
                evaluate(&source, "{}", "[]")
            );
            no_panic!(
                "negative zero huge overflow tree_json no panic",
                tree_json(&source)
            );
        }
    );
}

#[tear_pbt::test]
fn parse_is_deterministic() {
    checked!(
        "parse_is_deterministic",
        arbitrary_source(),
        |_cx, source: String| {
            let a = parse(&source);
            let b = parse(&source);
            prop_assert_eq!(a, b, "parse is deterministic");
        }
    );
}

#[tear_pbt::test]
fn tree_json_output_is_valid_json_for_every_ok() {
    checked!(
        "tree_json_output_is_valid_json_for_every_ok",
        arbitrary_source(),
        |_cx, source: String| {
            if let Ok(out) = tree_json(&source) {
                let parsed = serde_json::from_str::<Value>(&out);
                prop_assert!(parsed.is_ok(), "tree_json output is valid JSON");
            }
        }
    );
}

#[tear_pbt::test]
fn evaluate_output_is_valid_json_for_every_ok() {
    checked!(
        "evaluate_output_is_valid_json_for_every_ok",
        formula_gen(),
        |_cx, source: String| {
            if let Ok(out) = evaluate(&source, "{}", "[]") {
                prop_assert!(
                    serde_json::from_str::<Value>(&out).is_ok(),
                    "evaluate output is valid JSON"
                );
            }
        }
    );
}

#[tear_pbt::test]
fn deep_nesting_does_not_panic_or_overflow() {
    let report = property(gen::constant("x".to_string()), |_cx, _s: String| {
        let handle = std::thread::Builder::new()
            .stack_size(64 * 1024 * 1024)
            .spawn(|| {
                for n in [1usize, 10, 100, 1_000, 4_000] {
                    let paren = format!("={}{}{}", "(".repeat(n), "1", ")".repeat(n));
                    let _ = parse(&paren);
                    let _ = to_sql(&paren, SAFE_TABLE);
                    let _ = evaluate(&paren, "{}", "[]");
                    let _ = tree_json(&paren);
                }
                for n in [1usize, 10, 100, 1_000] {
                    let unary_neg = format!("={}1", "-".repeat(n));
                    let unary_pos = format!("={}1", "+".repeat(n));
                    let unary_not = format!("={}1", "NOT ".repeat(n));
                    let left_add = format!("={}1", "1+".repeat(n));
                    let left_mul = format!("={}1", "1*".repeat(n));
                    let right_pow = format!("={}1", "1^".repeat(n));
                    let concat = format!("={}1", "1&".repeat(n));
                    let calls = format!("={}{}{}", "SUM(".repeat(n), "1", ")".repeat(n));
                    let long_string = format!(
                        "={}",
                        render_source_string(&"x".repeat(n)).unwrap_or_default()
                    );
                    let long_number = format!("={}{}", "0".repeat(n), "1");
                    let sources = vec![
                        unary_neg,
                        unary_pos,
                        unary_not,
                        left_add,
                        left_mul,
                        right_pow,
                        concat,
                        calls,
                        long_string,
                        long_number,
                    ];
                    for source in sources {
                        let _ = parse(&source);
                        let _ = to_sql(&source, SAFE_TABLE);
                        let _ = evaluate(&source, "{}", "[]");
                        let _ = tree_json(&source);
                    }
                }
            })
            .expect("spawn deep nesting test thread");
        prop_assert!(
            handle.join().is_ok(),
            "deep nesting no panic or overflow on big stack"
        );
    })
    .runs(1)
    .suppress_health_check(HealthCheck::TooSlow)
    .slow_case_ms(None)
    .total_generation_timeout_ms(None)
    .check();
    println!(
        "TEAR_RUNS deep_nesting_does_not_panic_or_overflow runs={} rejected={}",
        report.runs, report.rejected
    );
}

const DEEP_NESTING_CHILD_ENV: &str = "LOSOS_TEAR_DEEP_NESTING_CHILD";
const DEEP_NESTING_TEST: &str = "deeply_nested_formula_does_not_overflow_stack";

fn deeply_nested_formula_source(n: usize) -> String {
    format!("={}{}{}", "(".repeat(n), "1", ")".repeat(n))
}

fn run_deeply_nested_child(n: usize) {
    let source = deeply_nested_formula_source(n);
    let handle = std::thread::Builder::new()
        .stack_size(2 * 1024 * 1024)
        .spawn(move || {
            let _ = parse(&source);
        })
        .expect("spawn 2 MiB test thread");
    handle.join().expect("deeply nested formula no panic");
}

fn run_deeply_nested_in_child_process(n: usize) -> bool {
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(_) => return false,
    };
    let status = std::process::Command::new(exe)
        .arg("--exact")
        .arg(DEEP_NESTING_TEST)
        .arg("--nocapture")
        .arg("--test-threads=1")
        .arg("--ignored")
        .env(DEEP_NESTING_CHILD_ENV, n.to_string())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    status.map(|status| status.success()).unwrap_or(false)
}

#[tear_pbt::test]
#[ignore = "known bug: deeply nested formula overflows the stack (tear finding 1, issue TBD)"]
fn deeply_nested_formula_does_not_overflow_stack() {
    if let Some(raw_n) = std::env::var_os(DEEP_NESTING_CHILD_ENV) {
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
#[ignore = "known bug: documented AND / OR operators are not accepted (tear finding 2, issue TBD)"]
fn documented_and_or_operators_are_accepted() {
    checked!(
        "documented_and_or_operators_are_accepted",
        gen::constant("x".to_string()),
        |_cx, _s: String| {
            prop_assert!(parse("=1 AND 1").is_ok(), "documented AND operator parses");
            prop_assert!(parse("=1 OR 1").is_ok(), "documented OR operator parses");
        }
    );
}

#[tear_pbt::test]
#[ignore = "known bug: aggregate ranges are mis-dispatched (tear finding 3, issue TBD)"]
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
                let got = evaluate(source, row, table).expect("aggregate evaluate returns Ok");
                let json: Value = serde_json::from_str(&got).expect("aggregate output is JSON");
                let actual = json.as_f64().expect("aggregate output is numeric");
                prop_assert_eq!(actual, expected, "aggregate range gives documented result");
            }
            let sql = to_sql("=COUNT(A1:A3)", SAFE_TABLE).expect("COUNT to_sql returns Ok");
            prop_assert!(
                !sql.contains("COUNT((SELECT COUNT("),
                "COUNT is not double-wrapped"
            );
        }
    );
}
