use super::*;

pub(crate) fn sample() -> Settings {
    Settings {
        sharing_my_storage: Toggle::On,
        host_name: "mattbox".into(),
        gpu_enable: Toggle::Off,
        proxy_enable: Toggle::Off,
        cluster_enable: Toggle::On,
        share_compute: Toggle::On,
        compute_window_start: "23:00".into(),
        compute_window_end: "07:00".into(),
        hardening_apparmor: Toggle::Off,
        hardening_malloc: Toggle::Off,
        hardening_nosmt: Toggle::Off,
        hardening_usbguard: Toggle::On,
    }
}

#[test]
fn overrides_match_the_web_uis_lines() {
    let mut s = sample();
    s.host_name = "a\"b${c}".into();
    let body = build_overrides_nix(
        &s,
        &[
            ("upgradeFlakeUri".into(), "\"github:x/y\"".into()),
            ("hostName".into(), "\"dropped\"".into()),
            ("apps.ports".into(), "[ ]".into()),
        ],
    );
    let lines: Vec<&str> = body.lines().collect();
    assert_eq!(lines[0], "{ ... }:");
    assert_eq!(lines[3], "  losos.hostName = \"a\\\"b\\${c}\";");
    assert_eq!(lines[4], "  losos.gpu.enable = false;");
    assert_eq!(lines[14], "  losos.apps.ports = [ ];");
    assert_eq!(lines[15], "  losos.upgradeFlakeUri = \"github:x/y\";");
    assert_eq!(lines[16], "}");
    assert!(body.ends_with("}\n"));
    assert!(!body.contains("dropped"));
}

#[test]
fn validators_follow_the_web_ui() {
    assert!(is_valid_time("23:59") && is_valid_time("00:00"));
    assert!(!is_valid_time("24:00") && !is_valid_time("7:00") && !is_valid_time("23:60"));
    assert!(is_valid_host_name("mattbox-2"));
    assert!(!is_valid_host_name("-x") && !is_valid_host_name("a b") && !is_valid_host_name(""));
}

#[test]
fn the_form_counts_changes_and_refuses_to_apply_a_bad_draft() {
    let mut form = Form::default();
    form.loaded(
        sample(),
        serde_json::json!({"available": false, "options": [], "stray": []}),
    );
    assert!(!form.dirty());
    form.set(SettingKey::GpuEnable, SettingValue::Bool(true));
    form.set(SettingKey::HostName, SettingValue::Text("box2".into()));
    assert_eq!(form.change_count(), 2);
    assert!(form.apply_body().is_some());
    form.set(SettingKey::HostName, SettingValue::Text("-box".into()));
    assert!(!form.valid());
    assert!(form.apply_body().is_none());
    form.discard();
    assert!(!form.dirty());
}

#[test]
fn extra_bools_join_the_draft_and_leave_when_they_match_the_default() {
    let mut form = Form::default();
    form.loaded(
        sample(),
        serde_json::json!({
            "available": true,
            "options": [{
                "name": "ai.disable",
                "editor": { "kind": "bool" },
                "default": true,
                "current": true,
                "set": null
            }],
            "stray": []
        }),
    );
    assert!(!form.dirty());
    assert!(form.extra_on("ai.disable"));
    form.set_extra_bool("ai.disable", false);
    assert_eq!(form.change_count(), 1);
    assert!(form
        .apply_body()
        .unwrap()
        .contains("losos.ai.disable = false;"));
    form.set_extra_bool("ai.disable", true);
    assert!(!form.dirty());
    assert!(!form.apply_body().unwrap().contains("ai.disable"));
}
