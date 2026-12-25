use super::*;
use alloc::format;
use alloc::vec;

#[test]
fn a_diff_names_changed_added_and_dropped_keys() {
    let old = "{\n  losos.hostName = \"a\";\n  losos.gpu.enable = true;\n  losos.x = 1;\n}";
    let new = "{\n  losos.hostName = \"b\";\n  losos.gpu.enable = true;\n  losos.y = 2;\n}";
    let changes = Overrides(old).changes_to(new);
    assert_eq!(
        changes,
        vec![
            Change::build()
                .key("hostName".into())
                .before(Some("\"a\"".into()))
                .after(Some("\"b\"".into()))
                .done(),
            Change::build()
                .key("y".into())
                .before(None)
                .after(Some("2".into()))
                .done(),
            Change::build()
                .key("x".into())
                .before(Some("1".into()))
                .after(None)
                .done(),
        ]
    );
    assert_eq!(Overrides(old).changes_to(old), [] as [Change; 0]);
}

#[test]
fn commit_messages_name_the_settings() {
    let changes = Overrides("{ losos.hostName = \"a\"; }")
        .changes_to("{\n  losos.hostName = \"b\";\n  losos.cluster.enable = true;\n}");
    let (subject, body) = Commit::of("Change", &changes).into_parts();
    assert_eq!(subject, "Change hostName, cluster.enable");
    assert_eq!(
        body,
        "losos.hostName: \"a\" -> \"b\"\nlosos.cluster.enable: (default) -> true"
    );
    let many: Vec<Change> = (0..5)
        .map(|i| {
            Change::build()
                .key(format!("k{i}"))
                .before(None)
                .after(Some("1".into()))
                .done()
        })
        .collect();
    assert_eq!(
        *Commit::of("Change", &many).subject(),
        "Change k0, k1, k2 and 2 more"
    );
    assert_eq!(
        *Commit::of("Reset", &[]).subject(),
        "Reset settings (no assignment changed)"
    );
}
