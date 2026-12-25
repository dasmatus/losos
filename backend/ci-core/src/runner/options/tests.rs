use super::*;

#[test]
fn options_are_split_like_a_shell() {
    assert_eq!(
        Words::split(r#"--health-cmd "pg_isready -U x" --health-interval=10s"#),
        ["--health-cmd", "pg_isready -U x", "--health-interval=10s"]
    );
    assert_eq!(Words::split("a '' b"), ["a", "", "b"]);
}

#[test]
fn options_become_compose_keys() {
    let mut said = Vec::new();
    let kept = Options::compose(
        r#"--privileged --health-cmd "redis-cli ping" --health-interval 5s -v /:/host --user 1000 -e A=b"#,
        &mut |line| said.push(line.to_string()),
    );
    assert_eq!(kept["user"], "1000");
    assert_eq!(
        kept["healthcheck"]["test"],
        json!(["CMD-SHELL", "redis-cli ping"])
    );
    assert_eq!(kept["healthcheck"]["interval"], "5s");
    assert_eq!(kept["environment"]["A"], "b");
    assert_eq!(said.len(), 2, "{said:?}");
}
