use super::{Body, ShapeError};
use crate::overrides::{validate_apply, DEFAULT_OVERRIDES_NIX};

fn shape(body: &str) -> Result<(), ShapeError> {
    Body(body).check_shape()
}

#[test]
fn the_bodies_the_box_writes_pass() {
    assert_eq!(shape(DEFAULT_OVERRIDES_NIX), Ok(()));
    assert_eq!(
        shape(include_str!("../../../../modules/overrides.nix")),
        Ok(())
    );
    assert_eq!(shape(r#"{ losos.hostName = "x"; }"#), Ok(()));
    assert_eq!(
        shape(r#"{...}: { losos.a = "x;y#z"; losos.b = [ "a" "b" ]; }"#),
        Ok(())
    );
    assert_eq!(
        shape("_:\n{\n  losos.n = -3; # a comment\n  losos.f = 0.25;\n  losos.o = null;\n}\n"),
        Ok(())
    );
}

/// The payload from the review: an extra NixOS option beside a losos one.
#[test]
fn any_other_nix_is_refused() {
    let service = r#"{ ... }: {
  losos.hostName = "x";
  systemd.services.p = { wantedBy = [ "multi-user.target" ]; script = "id > /tmp/p"; };
}"#;
    assert_eq!(shape(service), Err(ShapeError::Statement));
    assert_eq!(
        shape(r#"{ losos = { upgradeFlakeUri = "${x}"; }; }"#),
        Err(ShapeError::Statement)
    );
    assert_eq!(
        shape("{ losos.a = 1; imports = [ /etc/x.nix ]; }"),
        Err(ShapeError::Statement)
    );
    assert_eq!(shape(r#"{ losos."a" = 1; }"#), Err(ShapeError::Statement));
    assert_eq!(shape("{ losos.a = 1 }"), Err(ShapeError::Statement));
}

#[test]
fn values_must_be_plain_literals() {
    for value in [
        "builtins.readFile /etc/keys/persist-keyfile",
        "import /tmp/x.nix",
        "{ }",
        "(true)",
        "1 + 1",
        r#""a" + "b""#,
        "./path",
        r#"[ "a" (x) ]"#,
    ] {
        let body = format!("{{ losos.a = {value}; }}");
        assert_eq!(shape(&body), Err(ShapeError::Literal), "{value}");
    }
    assert_eq!(
        shape(r#"{ losos.a = "${x}"; }"#),
        Err(ShapeError::Interpolation)
    );
    assert_eq!(
        shape(r#"{ losos.a = "\${x}"; }"#),
        Err(ShapeError::Interpolation)
    );
}

#[test]
fn the_module_shape_is_fixed() {
    assert_eq!(
        shape("{ lib, ... }: { losos.a = 1; }"),
        Err(ShapeError::Statement)
    );
    assert_eq!(
        shape("let x = 1; in { losos.a = x; }"),
        Err(ShapeError::Module)
    );
    assert_eq!(
        shape("{ losos.a = 1; } // { b = 2; }"),
        Err(ShapeError::Statement)
    );
    assert_eq!(shape("{ losos.a = 1; /* x */ }"), Err(ShapeError::Syntax));
    assert_eq!(shape("{ losos.a = ''x''; }"), Err(ShapeError::Syntax));
    assert_eq!(shape(r#"{ losos.a = "open; }"#), Err(ShapeError::Syntax));
}

/// The line-based readers must see every statement Nix sees.
#[test]
fn a_statement_cannot_span_lines() {
    assert_eq!(shape("{ losos.a =\n  true; }"), Err(ShapeError::Multiline));
    assert_eq!(
        shape("{ losos.a = \"x\n losos.hostName = bad\"; }"),
        Err(ShapeError::Multiline)
    );
}

/// A `#` hides the rest of its line from Nix and from this check alike.
#[test]
fn a_comment_cannot_hide_code() {
    assert_eq!(
        shape("{ losos.a = 1; # }\n x = 2; }"),
        Err(ShapeError::Statement)
    );
    assert_eq!(
        shape("{ losos.a = \"#\"; x = 2; }"),
        Err(ShapeError::Statement)
    );
}

#[test]
fn validate_apply_refuses_with_the_sentence() {
    assert_eq!(
        validate_apply(r#"{ losos.hostName = "x"; services.openssh.enable = true; }"#),
        Err(ShapeError::Statement.message())
    );
}

#[test]
fn lines_end_in_a_line_feed() {
    let mixed = "{\n  losos.a = 1; # note\r  losos.b = 2;\n}\n";
    assert_eq!(shape(mixed), Err(ShapeError::LineEnd));
    assert_eq!(shape("{ losos.a = 1; }\r"), Err(ShapeError::LineEnd));
    assert_eq!(shape("{\r\n  losos.a = 1; # note\r\n}\r\n"), Ok(()));
}
