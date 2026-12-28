use super::*;
use alloc::format;

#[test]
fn a_body_of_fitting_literals_passes() {
    let doc = sample();
    let body = "{ ... }:\n{\n  losos.hostName = \"box2\";\n  losos.repos.enable = false;\n  \
                losos.repos.site.defaultPrivate = \"private\";\n  losos.storage.fillPercent = 75;\n  \
                losos.cluster.idleLoadThreshold = 0.5;\n  \
                losos.cache.substituters = [ \"https://a\" \"https://b\" ];\n  \
                losos.tls.certFile = null;\n  losos.cfd.enable = true;\n}\n";
    // `cfd.enable` is checked as edgeGateway.tunnel.enable, the option it became.
    assert_eq!(doc.check_body(body), Ok(()));
    let body = body.replace("losos.cfd.enable = true", "losos.cfd.enable = 1");
    let err = doc.check_body(&body).unwrap_err();
    assert!(err.value().contains("losos.cfd.enable"), "{err}");
}

#[test]
fn an_undeclared_key_is_refused_by_name() {
    let err = sample().check_body("{ losos.ghost = true; }").unwrap_err();
    assert_eq!(
        *err.value(),
        "losos.ghost is not an option this box declares"
    );
    // A second assignment on the same line is gated like the first.
    let one_line = r#"{ ... }: { losos.hostName = "mattbox"; losos.ghost = true; }"#;
    let err = sample().check_body(one_line).unwrap_err();
    assert_eq!(
        *err.value(),
        "losos.ghost is not an option this box declares"
    );
}

#[test]
fn the_installer_owned_and_package_options_are_refused() {
    let doc = sample();
    let err = doc.check_body("{ losos.tpm.enable = false; }").unwrap_err();
    assert!(err.value().contains("set by the installer"), "{err}");
    let err = doc
        .check_body("{ losos.backend.package = null; }")
        .unwrap_err();
    assert!(err.value().contains("chosen by the flake"), "{err}");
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
        let err = doc.check_body(&format!("{{ {line} }}")).unwrap_err();
        assert!(err.value().contains(expect), "{line}: {err}");
    }
}

#[test]
fn interpolation_is_refused_whatever_the_kind() {
    let err = sample()
        .check_body(
            "{ losos.hostName = \"${builtins.readFile \"/var/secrets/losos-admin-token\"}\"; }",
        )
        .unwrap_err();
    assert!(err.value().contains("Nix interpolation"), "{err}");
}

#[test]
fn nix_strings_unescape_and_refuse_two_strings() {
    assert_eq!(Literal::new("\"a b\"").string(), Some("a b".into()));
    assert_eq!(
        Literal::new("\"say \\\"hi\\\"\"").string(),
        Some("say \"hi\"".into())
    );
    assert_eq!(Literal::new("\"a\" \"b\"").string(), None);
    assert_eq!(Literal::new("a").string(), None);
    assert_eq!(Literal::new("\"unterminated").string(), None);
}
