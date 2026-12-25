use super::*;
use crate::overrides::Overrides;
use serde_json::json;

fn doc() -> OptionsDoc {
    serde_json::from_value(json!({
            "version": 1,
            "options": [
                { "name": "cloud.trashDays", "group": "cloud",
                  "editor": { "kind": "int", "min": 1, "max": 3650 }, "nixType": "int" },
                { "name": "repos.site.defaultPrivate", "group": "repos",
                  "editor": { "kind": "enum", "values": ["last", "private", "public"] }, "nixType": "enum" },
                { "name": "repos.site.requireSignIn", "group": "repos",
                  "editor": { "kind": "bool" }, "nixType": "bool" },
                { "name": "hostName", "group": "general",
                  "editor": { "kind": "str" }, "nixType": "str" },
                { "name": "repos.site.fixedOne", "group": "repos",
                  "editor": { "kind": "bool" }, "nixType": "bool", "fixed": "installer" }
            ]
        }))
        .expect("a test document")
}

#[test]
fn only_the_apps_settings_and_the_ai_switches_are_site_settings() {
    assert!(is_site("cloud.trashDays"));
    assert!(is_site("repos.site.defaultPrivate"));
    assert!(is_site("ai.disable"));
    assert!(is_site("ai.office.enable"));
    assert!(is_site("assistant.enable"));
    assert!(is_site("builder.enable"));
    assert!(is_site("tag.enable"));
    assert!(is_site("calls.agent.enable"));
    assert!(is_site("cloud.photos.faces"));
    assert!(!is_site("repos.site."));
    assert!(!is_site("repos.siteX.a"));
    assert!(!is_site("cloud.trashDaysX"));
    assert!(!is_site("hostName"));
    assert!(!is_site("sharingMyStorage"));
    assert!(!is_site("cloud.enable"));
}

#[test]
fn lending_and_the_model_stay_with_the_owner() {
    for name in [
        "inference.lend.enable",
        "inference.lend.memoryMiB",
        "ai.lend.enable",
        "ai.model",
        "ai.contextTokens",
    ] {
        assert!(!is_site(name), "{name}");
    }
}

#[test]
fn the_view_carries_only_site_options() {
    let v = view(&doc(), Overrides::shipped());
    let names: Vec<&str> = v["options"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["name"].as_str().unwrap())
        .collect();
    assert!(!names.contains(&"hostName"), "{names:?}");
    assert!(names.contains(&"cloud.trashDays"));
    assert_eq!(v["stray"], json!([]));
}

#[test]
fn each_change_is_checked_by_name_and_kind() {
    let d = doc();
    assert!(check(&d, "cloud.trashDays", Some("30")).is_ok());
    assert!(check(&d, "cloud.trashDays", None).is_ok());
    assert!(check(&d, "cloud.trashDays", Some("0")).is_err());
    assert!(check(&d, "cloud.trashDays", Some("30; losos.hostName = \"x\"")).is_err());
    assert!(
        check(&d, "git.site.defaultPrivate", Some("\"public\"")).is_ok(),
        "legacy spelling canonicalises"
    );
    assert!(check(
        &d,
        "repos.site.defaultPrivate",
        Some("\"public\"; losos.hostName = \"x\"")
    )
    .is_err());
    assert!(check(&d, "repos.site.defaultPrivate", Some("\"pub\nlic\"")).is_err());
    assert!(check(
        &d,
        "repos.site.defaultPrivate",
        Some("\"${builtins.readFile \"/x\"}\"")
    )
    .is_err());
    assert!(check(&d, "hostName", Some("\"x\"")).is_err());
    assert!(check(&d, "repos.site.notDeclared", Some("1")).is_err());
    assert!(check(&d, "repos.site.fixedOne", Some("true")).is_err());
}

#[test]
fn a_patch_touches_only_the_named_lines() {
    let one = patch(
        Overrides::shipped(),
        &[("cloud.trashDays".into(), Some("30".into()))],
    )
    .unwrap();
    assert_eq!(
        Overrides::new(&one).lookup("cloud.trashDays").as_deref(),
        Some("30")
    );
    assert_eq!(
        Overrides::new(&one).lookup("hostName").as_deref(),
        Some("\"losos\"")
    );
    assert!(one.trim_end().ends_with('}'));
    assert_eq!(
        Overrides::new(&one).assignments().len(),
        Overrides::new(Overrides::shipped()).assignments().len() + 1
    );

    let two = patch(&one, &[("cloud.trashDays".into(), Some("60".into()))]).unwrap();
    assert_eq!(
        Overrides::new(&two).lookup("cloud.trashDays").as_deref(),
        Some("60")
    );
    assert_eq!(two.matches("trashDays").count(), 1);

    let back = patch(&two, &[("cloud.trashDays".into(), None)]).unwrap();
    assert_eq!(back, Overrides::shipped());
}

#[test]
fn a_shared_line_is_refused_not_half_rewritten() {
    let body = "{ ... }:\n{\n  losos.hostName = \"a\"; losos.cloud.trashDays = 5;\n}\n";
    assert!(patch(body, &[("cloud.trashDays".into(), Some("9".into()))]).is_err());
    assert!(patch(body, &[("cloud.trashDays".into(), None)]).is_err());
}
