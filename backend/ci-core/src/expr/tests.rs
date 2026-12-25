//! Tests of `expr`.

use super::*;
use serde_json::json;

/// The contexts the tests evaluate in.
struct Contexts;

impl Contexts {
    fn all() -> Map<String, Value> {
        json!({
            "github": { "ref": "refs/heads/main", "event_name": "push", "sha": "abc" },
            "matrix": { "os": "ubuntu", "node": 20 },
            "env": { "NAME": "LosOS" },
            "steps": { "build": { "outputs": { "size": "12" }, "outcome": "success" } },
            "needs": { "a": { "result": "success" }, "b": { "result": "failure" } },
            "list": [{ "name": "x" }, { "name": "y" }],
        })
        .as_object()
        .unwrap()
        .clone()
    }

    fn ev(src: &str) -> Value {
        Scope::new(&Self::all()).evaluate(src).unwrap()
    }
}

#[test]
fn literals_and_operators() {
    assert_eq!(Contexts::ev("1 == 1.0"), json!(true));
    assert_eq!(Contexts::ev("'abc' == 'ABC'"), json!(true));
    assert_eq!(Contexts::ev("'1' == 1"), json!(true));
    assert_eq!(Contexts::ev("null == 0"), json!(true));
    assert_eq!(Contexts::ev("'' || 'fallback'"), json!("fallback"));
    assert_eq!(Contexts::ev("'x' && 'y'"), json!("y"));
    assert_eq!(Contexts::ev("!0"), json!(true));
    assert_eq!(Contexts::ev("0x10 > 15"), json!(true));
    assert_eq!(Contexts::ev("'it''s'"), json!("it's"));
    assert_eq!(Contexts::ev("-1.5 < 0"), json!(true));
    assert_eq!(Contexts::ev("(1 == 2) || (2 >= 2)"), json!(true));
}

#[test]
fn contexts() {
    assert_eq!(Contexts::ev("github.ref"), json!("refs/heads/main"));
    assert_eq!(Contexts::ev("github['event_name']"), json!("push"));
    assert_eq!(Contexts::ev("matrix.node"), json!(20));
    assert_eq!(Contexts::ev("steps.build.outputs.size"), json!("12"));
    assert_eq!(Contexts::ev("steps.missing.outputs.size"), json!(null));
    assert_eq!(Contexts::ev("list.*.name"), json!(["x", "y"]));
    assert_eq!(Contexts::ev("list[1].name"), json!("y"));
    assert_eq!(
        Contexts::ev("contains(needs.*.result, 'failure')"),
        json!(true)
    );
    assert_eq!(Contexts::ev("GITHUB.REF"), json!("refs/heads/main"));
}

#[test]
fn functions() {
    assert_eq!(
        Contexts::ev("contains('Hello world', 'WORLD')"),
        json!(true)
    );
    assert_eq!(
        Contexts::ev("startsWith(github.ref, 'refs/heads/')"),
        json!(true)
    );
    assert_eq!(Contexts::ev("endsWith('a.tar.gz', '.GZ')"), json!(true));
    assert_eq!(
        Contexts::ev("format('{0} on {1}{{x}}', env.NAME, matrix.os)"),
        json!("LosOS on ubuntu{x}")
    );
    assert_eq!(Contexts::ev("join(list.*.name, '+')"), json!("x+y"));
    assert_eq!(Contexts::ev("fromJSON('{\"a\":[1,2]}').a[1]"), json!(2));
    assert_eq!(Contexts::ev("toJSON(matrix.node)"), json!("20"));
    assert_eq!(Contexts::ev("hashFiles('**/Cargo.lock')"), json!(""));
}

#[test]
fn conditions() {
    let contexts = Contexts::all();
    let ok = Scope::new(&contexts);
    let failed = Scope {
        failed: true,
        ..Scope::new(&contexts)
    };
    assert!(ok.condition(None).unwrap());
    assert!(!failed.condition(None).unwrap());
    assert!(ok.condition(Some("github.event_name == 'push'")).unwrap());
    assert!(!failed
        .condition(Some("github.event_name == 'push'"))
        .unwrap());
    assert!(failed.condition(Some("${{ failure() }}")).unwrap());
    assert!(failed.condition(Some("always()")).unwrap());
    assert!(!ok
        .condition(Some("${{ github.ref == 'refs/heads/dev' }}"))
        .unwrap());
}

#[test]
fn interpolation() {
    let contexts = Contexts::all();
    let scope = Scope::new(&contexts);
    assert_eq!(
        scope
            .interpolate("node-${{ matrix.node }} on ${{ matrix.os }}")
            .unwrap(),
        "node-20 on ubuntu"
    );
    assert_eq!(scope.interpolate("${{ '}}' }}").unwrap(), "}}");
    assert_eq!(
        scope
            .interpolate_value(&json!("${{ fromJSON('[1,2]') }}"))
            .unwrap(),
        json!([1, 2])
    );
    assert!(scope.interpolate("${{ nope( }}").is_err());
}

#[test]
fn whole_numbers_read_as_integers() {
    for (num, text) in [
        ("3.0", "3"),
        ("-3.0", "-3"),
        ("-0.0", "0"),
        ("2.5", "2.5"),
        ("-0.5", "-0.5"),
        ("8999999999999999", "8999999999999999"),
        ("1e16", "1e+16"),
        ("Infinity", ""),
    ] {
        assert_eq!(Loose::to_text(&Contexts::ev(num)), text, "{num}");
    }
}
