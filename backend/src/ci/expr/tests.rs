//! Tests of `expr`.

use super::*;
use serde_json::json;

fn ctx() -> Map<String, Value> {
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
    let c = ctx();
    evaluate(src, &Scope::new(&c)).unwrap()
}

#[test]
fn literals_and_operators() {
    assert_eq!(ev("1 == 1.0"), json!(true));
    assert_eq!(ev("'abc' == 'ABC'"), json!(true));
    assert_eq!(ev("'1' == 1"), json!(true));
    assert_eq!(ev("null == 0"), json!(true));
    assert_eq!(ev("'' || 'fallback'"), json!("fallback"));
    assert_eq!(ev("'x' && 'y'"), json!("y"));
    assert_eq!(ev("!0"), json!(true));
    assert_eq!(ev("0x10 > 15"), json!(true));
    assert_eq!(ev("'it''s'"), json!("it's"));
    assert_eq!(ev("-1.5 < 0"), json!(true));
    assert_eq!(ev("(1 == 2) || (2 >= 2)"), json!(true));
}

#[test]
fn contexts() {
    assert_eq!(ev("github.ref"), json!("refs/heads/main"));
    assert_eq!(ev("github['event_name']"), json!("push"));
    assert_eq!(ev("matrix.node"), json!(20));
    assert_eq!(ev("steps.build.outputs.size"), json!("12"));
    assert_eq!(ev("steps.missing.outputs.size"), json!(null));
    assert_eq!(ev("list.*.name"), json!(["x", "y"]));
    assert_eq!(ev("list[1].name"), json!("y"));
    assert_eq!(ev("contains(needs.*.result, 'failure')"), json!(true));
    assert_eq!(ev("GITHUB.REF"), json!("refs/heads/main"));
}

#[test]
fn functions() {
    assert_eq!(ev("contains('Hello world', 'WORLD')"), json!(true));
    assert_eq!(ev("startsWith(github.ref, 'refs/heads/')"), json!(true));
    assert_eq!(ev("endsWith('a.tar.gz', '.GZ')"), json!(true));
    assert_eq!(
        ev("format('{0} on {1}{{x}}', env.NAME, matrix.os)"),
        json!("LosOS on ubuntu{x}")
    );
    assert_eq!(ev("join(list.*.name, '+')"), json!("x+y"));
    assert_eq!(ev("fromJSON('{\"a\":[1,2]}').a[1]"), json!(2));
    assert_eq!(ev("toJSON(matrix.node)"), json!("20"));
    assert_eq!(ev("hashFiles('**/Cargo.lock')"), json!(""));
}

#[test]
fn conditions() {
    let c = ctx();
    let ok = Scope::new(&c);
    let failed = Scope {
        failed: true,
        ..Scope::new(&c)
    };
    assert!(condition(None, &ok).unwrap());
    assert!(!condition(None, &failed).unwrap());
    assert!(condition(Some("github.event_name == 'push'"), &ok).unwrap());
    assert!(!condition(Some("github.event_name == 'push'"), &failed).unwrap());
    assert!(condition(Some("${{ failure() }}"), &failed).unwrap());
    assert!(condition(Some("always()"), &failed).unwrap());
    assert!(!condition(Some("${{ github.ref == 'refs/heads/dev' }}"), &ok).unwrap());
}

#[test]
fn interpolation() {
    let c = ctx();
    let s = Scope::new(&c);
    assert_eq!(
        interpolate("node-${{ matrix.node }} on ${{ matrix.os }}", &s).unwrap(),
        "node-20 on ubuntu"
    );
    assert_eq!(interpolate("${{ '}}' }}", &s).unwrap(), "}}");
    assert_eq!(
        interpolate_value(&json!("${{ fromJSON('[1,2]') }}"), &s).unwrap(),
        json!([1, 2])
    );
    assert!(interpolate("${{ nope( }}", &s).is_err());
}
