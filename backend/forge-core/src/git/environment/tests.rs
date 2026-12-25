use super::Environment;

#[test]
fn hooks_are_set_only_where_they_run() {
    let plain = Environment {
        home: "/state".into(),
        path: "/bin".into(),
        hooks: None,
    };
    let hooked = Environment {
        hooks: Some("/hooks".into()),
        ..plain.clone()
    };
    assert_eq!(plain.pairs().len(), 5);
    let pairs = hooked.pairs();
    assert_eq!(pairs.len(), 8);
    assert_eq!(pairs[7], ("GIT_CONFIG_VALUE_0", "/hooks".into()));
}
