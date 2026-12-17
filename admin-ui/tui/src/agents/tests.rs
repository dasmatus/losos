use super::*;

#[test]
fn every_tool_has_one_id_and_a_way_to_be_found() {
    for (i, t) in TOOLS.iter().enumerate() {
        assert!(!t.programs.is_empty() || !t.dirs.is_empty(), "{}", t.id);
        assert!(TOOLS[..i].iter().all(|o| o.id != t.id), "{}", t.id);
        assert!(
            t.id.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
            "{}",
            t.id
        );
        if !matches!(t.method, Method::Json { .. }) {
            assert!(!t.programs.is_empty(), "{} needs its program", t.id);
        }
    }
}

#[test]
fn only_a_losos_mcp_entry_is_ours() {
    let launch = Launch::for_host("/home/me/.local/bin/losos", "https://box.local");
    for shape in [Shape::Plain, Shape::Typed("stdio"), Shape::Opencode] {
        assert!(is_ours(&launch.entry(shape)), "{shape:?}");
    }
    assert!(!is_ours(
        &json!({ "command": "npx", "args": ["losos", "mcp"] })
    ));
    assert!(!is_ours(
        &json!({ "command": "/usr/bin/losos", "args": ["open"] })
    ));
    assert!(!is_ours(&json!({ "url": "https://example.org/mcp" })));
}

#[test]
fn codex_records_the_plugin_under_its_own_header() {
    let on = "[marketplaces.losos]\nsource = \"/x\"\n\n[plugins.\"losos@losos\"]\nenabled = true\n";
    assert!(codex_enabled(on));
    assert!(!codex_enabled(&on.replace("true", "false")));
    assert!(!codex_enabled("[plugins.\"other@x\"]\nenabled = true\n"));
    assert!(!codex_enabled(""));
}

#[test]
fn the_plugin_version_is_strict_semver() {
    let v = version();
    assert_eq!(v.split('.').count(), 3);
    assert!(v.split('.').all(|p| p.parse::<u64>().is_ok()));
}
