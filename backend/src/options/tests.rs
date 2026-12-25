use super::*;
#[cfg(test)]
mod literals;

/// A small document in the shape `nix/options-doc.nix` produces.
pub(crate) fn sample() -> OptionsDoc {
    parse(
        r#"{
              "version": 1,
              "options": [
                {"name":"sharingMyStorage","group":"general","editor":{"kind":"bool"},"nixType":"boolean",
                 "default":true,"current":true,"danger":false,"fixed":null,"readOnly":false},
                {"name":"hostName","group":"general","editor":{"kind":"str"},"nixType":"string",
                 "description":"The box's name.","default":"mattbox","current":"mattbox","danger":true,"fixed":null,"readOnly":false},
                {"name":"repos.enable","group":"repos","editor":{"kind":"bool"},"nixType":"boolean",
                 "default":true,"current":true,"danger":false,"fixed":null,"readOnly":false},
                {"name":"repos.site.defaultPrivate","group":"repos","editor":{"kind":"enum","values":["last","private","public"]},"nixType":"one of",
                 "default":"last","current":"last","danger":false,"fixed":null,"readOnly":false},
                {"name":"vms.host","group":"vms","editor":{"kind":"bool"},"nixType":"boolean",
                 "default":false,"current":false,"danger":false,"fixed":null,"readOnly":false,"needs":"sharingMyStorage"},
                {"name":"storage.fillPercent","group":"storage","editor":{"kind":"int","min":50,"max":100},"nixType":"integer",
                 "default":90,"current":90,"danger":true,"fixed":null,"readOnly":false},
                {"name":"cluster.idleLoadThreshold","group":"cluster","editor":{"kind":"float"},"nixType":"float",
                 "default":0.25,"current":0.25,"danger":true,"fixed":null,"readOnly":false},
                {"name":"cache.substituters","group":"cache","editor":{"kind":"list"},"nixType":"list of string",
                 "default":["https://proxy.losos.dasmat.us"],"current":["https://proxy.losos.dasmat.us"],"danger":true,"fixed":null,"readOnly":false},
                {"name":"tls.certFile","group":"tls","editor":{"kind":"nullable","inner":{"kind":"str","form":"path"}},"nixType":"null or string",
                 "default":null,"current":"/var/secrets/x","danger":false,"fixed":null,"readOnly":false},
                {"name":"edgeGateway.tunnel.enable","group":"edgeGateway","editor":{"kind":"bool"},"nixType":"boolean",
                 "default":false,"current":false,"danger":true,"fixed":null,"readOnly":false},
                {"name":"tpm.enable","group":"tpm","editor":{"kind":"bool"},"nixType":"boolean",
                 "default":true,"current":true,"danger":false,"fixed":"installer","readOnly":true},
                {"name":"backend.package","group":"backend","editor":{"kind":"opaque","reason":"null or package"},"nixType":"null or package",
                 "default":{"package":"losos-ctl"},"current":{"package":"losos-ctl"},"danger":true,"fixed":null,"readOnly":true}
              ],
              "excluded": {"edgeGateway.server": "the VPS side"}
            }"#,
    )
    .unwrap()
}

#[test]
fn the_editor_kinds_round_trip_through_serde() {
    let doc = sample();
    assert_eq!(
        doc.find("hostName").unwrap().editor,
        Editor::Str {
            pattern: None,
            form: None
        }
    );
    assert_eq!(
        doc.find("storage.fillPercent").unwrap().editor,
        Editor::Int {
            min: Some(50),
            max: Some(100)
        }
    );
    assert_eq!(
        doc.find("tls.certFile").unwrap().editor,
        Editor::Nullable {
            inner: Box::new(Editor::Str {
                pattern: None,
                form: Some("path".into())
            })
        }
    );
    let back =
        serde_json::to_value(&doc.find("repos.site.defaultPrivate").unwrap().editor).unwrap();
    assert_eq!(
        back,
        json!({"kind":"enum","values":["last","private","public"]})
    );
}

#[test]
fn an_unknown_version_is_refused() {
    assert!(parse(r#"{"version": 2, "options": []}"#).is_err());
}

#[test]
fn join_adds_the_set_literal_and_lists_strays() {
    let doc = sample();
    let out = join(
        &doc,
        "{ ... }:\n{\n  losos.hostName = \"box2\";\n  losos.cfd.enable = true;\n  losos.keyring.enable = true;\n  losos.ghost = 1;\n}\n",
    );
    let opts = out["options"].as_array().unwrap();
    let by = |n: &str| opts.iter().find(|o| o["name"] == n).unwrap().clone();
    assert_eq!(by("hostName")["set"], "\"box2\"");
    assert_eq!(by("repos.enable")["set"], Value::Null);
    // The legacy spelling lands on the option it became, and a retired
    // one is no stray: lososd drops it on the next write.
    assert_eq!(by("edgeGateway.tunnel.enable")["set"], "true");
    assert_eq!(out["stray"], json!([{"key": "ghost", "value": "1"}]));
    assert_eq!(out["available"], true);
    let out = join(&doc, "{ ... }:\n{\n  losos.git.enable = false;\n}\n");
    let opts = out["options"].as_array().unwrap();
    let git = opts.iter().find(|o| o["name"] == "repos.enable").unwrap();
    assert_eq!(git["set"], "false", "the old switch is LosOS Repos's now");
    assert_eq!(out["stray"], json!([]));
}

#[test]
fn join_keeps_needs_and_leaves_it_off_the_rest() {
    let doc = sample();
    let out = join(&doc, "{ ... }:\n{\n}\n");
    let opts = out["options"].as_array().unwrap();
    let by = |n: &str| opts.iter().find(|o| o["name"] == n).unwrap().clone();
    assert_eq!(by("vms.host")["needs"], "sharingMyStorage");
    assert!(by("repos.enable").get("needs").is_none());
}

#[test]
fn a_body_of_fitting_literals_passes() {
    let doc = sample();
    let body = "{ ... }:\n{\n  losos.hostName = \"box2\";\n  losos.repos.enable = false;\n  \
                    losos.repos.site.defaultPrivate = \"private\";\n  losos.storage.fillPercent = 75;\n  \
                    losos.cluster.idleLoadThreshold = 0.5;\n  \
                    losos.cache.substituters = [ \"https://a\" \"https://b\" ];\n  \
                    losos.tls.certFile = null;\n  losos.cfd.enable = true;\n}\n";
    // `cfd.enable` is checked as edgeGateway.tunnel.enable, the option it became.
    assert_eq!(check_body(&doc, body), Ok(()));
    let body = body.replace("losos.cfd.enable = true", "losos.cfd.enable = 1");
    let err = check_body(&doc, &body).unwrap_err();
    assert!(err.0.contains("losos.cfd.enable"), "{err}");
}

#[test]
fn an_undeclared_key_is_refused_by_name() {
    let err = check_body(&sample(), "{ losos.ghost = true; }").unwrap_err();
    assert_eq!(err.0, "losos.ghost is not an option this box declares");
    // A second assignment on the same line is gated like the first.
    let one_line = r#"{ ... }: { losos.hostName = "mattbox"; losos.ghost = true; }"#;
    let err = check_body(&sample(), one_line).unwrap_err();
    assert_eq!(err.0, "losos.ghost is not an option this box declares");
}

#[test]
fn the_installer_owned_and_package_options_are_refused() {
    let doc = sample();
    let err = check_body(&doc, "{ losos.tpm.enable = false; }").unwrap_err();
    assert!(err.0.contains("set by the installer"), "{err}");
    let err = check_body(&doc, "{ losos.backend.package = null; }").unwrap_err();
    assert!(err.0.contains("chosen by the flake"), "{err}");
}

#[test]
fn literals_of_the_wrong_kind_are_refused_with_the_rule() {
    let doc = sample();
    let cases = [
        ("losos.repos.enable = \"yes\";", "must be true or false"),
        (
            "losos.storage.fillPercent = 10;",
            "must be between 50 and 100",
        ),
        (
            "losos.storage.fillPercent = \"90\";",
            "must be a whole number",
        ),
        ("losos.cluster.idleLoadThreshold = 1;", "must be a decimal"),
        (
            "losos.repos.site.defaultPrivate = \"open\";",
            "must be one of last, private, public",
        ),
        ("losos.hostName = box;", "must be a double-quoted string"),
        (
            "losos.cache.substituters = \"https://a\";",
            "must be a list",
        ),
        (
            "losos.cache.substituters = [ https://a ];",
            "must be a list",
        ),
        ("losos.tls.certFile = 3;", ", or null"),
    ];
    for (line, expect) in cases {
        let err = check_body(&doc, &format!("{{ {line} }}")).unwrap_err();
        assert!(err.0.contains(expect), "{line}: {err}");
    }
}

#[test]
fn interpolation_is_refused_whatever_the_kind() {
    let err = check_body(
        &sample(),
        "{ losos.hostName = \"${builtins.readFile \"/var/secrets/losos-admin-token\"}\"; }",
    )
    .unwrap_err();
    assert!(err.0.contains("Nix interpolation"), "{err}");
}

#[test]
fn nix_strings_unescape_and_refuse_two_strings() {
    assert_eq!(nix_string("\"a b\""), Some("a b".into()));
    assert_eq!(nix_string("\"say \\\"hi\\\"\""), Some("say \"hi\"".into()));
    assert_eq!(nix_string("\"a\" \"b\""), None);
    assert_eq!(nix_string("a"), None);
    assert_eq!(nix_string("\"unterminated"), None);
}
