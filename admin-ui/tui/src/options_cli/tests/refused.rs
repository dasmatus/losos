use super::*;

#[test]
fn dollar_brace_is_always_refused() {
    let kinds = [
        Editor::Bool,
        Editor::Str {
            pattern: None,
            form: None,
        },
        Editor::Int {
            min: None,
            max: None,
        },
        Editor::Float,
        Editor::Enum {
            values: vec!["a".into()],
        },
        Editor::List,
        Editor::Nullable {
            inner: Box::new(Editor::Str {
                pattern: None,
                form: None,
            }),
        },
    ];
    for kind in kinds {
        assert_eq!(
            value_to_literal(&kind, "x${builtins.readFile \"/etc/passwd\"}").unwrap_err(),
            ValueError::Interpolation,
            "{kind:?}"
        );
    }
    // Even inside a list item.
    assert_eq!(
        value_to_literal(&Editor::List, "a,${x}").unwrap_err(),
        ValueError::Interpolation
    );
    // Even on a nullable inner value.
    assert_eq!(
        value_to_literal(
            &Editor::Nullable {
                inner: Box::new(Editor::Str {
                    pattern: None,
                    form: None
                })
            },
            "${x}"
        )
        .unwrap_err(),
        ValueError::Interpolation
    );
}

// ── owned-name handling ──

#[test]
fn owned_names_live_in_settings_not_extras() {
    let opts = options();
    let s = settings();
    assert!(OWNED_NAMES.iter().all(|n| is_owned(n)));
    // A bool owned name changes its Settings field, no extra line.
    let plan = plan_set(&opts, &s, "gpu.enable", "on").unwrap();
    assert!(plan.new_body.contains("losos.gpu.enable = true;"));
    assert!(!plan.new_body.contains("losos.gpu.enable = on;"));
    // `losos.` prefix is optional.
    let plan = plan_set(&opts, &s, "losos.gpu.enable", "off").unwrap();
    assert!(plan.new_body.contains("losos.gpu.enable = false;"));
    // hostName with is_valid_host_name.
    let plan = plan_set(&opts, &s, "hostName", "mattbox-2").unwrap();
    assert!(plan.new_body.contains("losos.hostName = \"mattbox-2\";"));
    assert!(!plan.new_body.contains("losos.hostName = \"mattbox\";"));
    // and validators refuse.
    assert!(matches!(
        plan_set(&opts, &s, "hostName", "-bad").unwrap_err(),
        Refusal::Value {
            error: ValueError::HostName,
            ..
        }
    ));
    assert!(matches!(
        plan_set(&opts, &s, "hostName", "a b").unwrap_err(),
        Refusal::Value {
            error: ValueError::HostName,
            ..
        }
    ));
    // compute window times with is_valid_time.
    let plan = plan_set(&opts, &s, "cluster.computeWindow.start", "05:30").unwrap();
    assert!(plan
        .new_body
        .contains("losos.cluster.computeWindow.start = \"05:30\";"));
    assert!(matches!(
        plan_set(&opts, &s, "cluster.computeWindow.start", "25:00").unwrap_err(),
        Refusal::Value {
            error: ValueError::Time,
            ..
        }
    ));
    assert!(matches!(
        plan_set(&opts, &s, "cluster.computeWindow.end", "7:00").unwrap_err(),
        Refusal::Value {
            error: ValueError::Time,
            ..
        }
    ));
    // owned names are still always written (the 12 lines stay).
    let n = plan.new_body.matches("losos.").count();
    assert!(n >= 12);
}
