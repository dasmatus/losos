//! Rule 8, `no_std` by default, and the crates its proof builds.

use crate::bare::BareBuild;
use crate::no_std::{CrateRoot, NoStdCheck};
use crate::rule::Finding;
use crate::syntax::SyntaxCheck;
use crate::workspace::{Member, Workspace};

struct Manifest;

impl Manifest {
    /// A library called `name` whose `[package.metadata]` is `metadata`.
    fn member(name: &str, kind: &str, metadata: &serde_json::Value) -> Member {
        serde_json::from_value(serde_json::json!({
            "name": name,
            "manifest_path": "/w/Cargo.toml",
            "targets": [{ "kind": [kind], "src_path": "/w/src/lib.rs" }],
            "metadata": metadata,
        }))
        .unwrap()
    }

    fn with(metadata: &serde_json::Value) -> Member {
        Self::member("thing", "lib", metadata)
    }
}

#[test]
fn only_the_plain_attribute_counts() {
    assert!(CrateRoot::new("//! Docs.\n#![no_std]\n").is_no_std());
    assert!(!CrateRoot::new("//! Docs.\n").is_no_std());
    assert!(!CrateRoot::new("#![cfg_attr(not(test), no_std)]\n").is_no_std());
}

#[test]
fn a_std_crate_says_why() {
    let silent = Manifest::with(&serde_json::Value::Null);
    assert_eq!(NoStdCheck::check(&silent, &[true]), [] as [Finding; 0]);
    assert_eq!(NoStdCheck::check(&silent, &[false]).len(), 1);
    assert_eq!(NoStdCheck::check(&silent, &[true, false]).len(), 1);
    let said = Manifest::with(&serde_json::json!({ "losos": { "std": "opens sockets" } }));
    assert_eq!(NoStdCheck::check(&said, &[false]), [] as [Finding; 0]);
    let empty = Manifest::with(&serde_json::json!({ "losos": { "std": " " } }));
    assert_eq!(NoStdCheck::check(&empty, &[false]).len(), 1);
}

#[test]
fn a_reason_nobody_needs_any_more_fails() {
    let said = Manifest::with(&serde_json::json!({ "losos": { "std": "opens sockets" } }));
    assert_eq!(NoStdCheck::check(&said, &[true]).len(), 1);
}

#[test]
fn a_std_program_does_not_hide_its_library() {
    let said = Manifest::with(&serde_json::json!({ "losos": { "std": "opens sockets" } }));
    assert_eq!(NoStdCheck::check(&said, &[true, false]).len(), 1);
}

#[test]
fn a_std_dependency_is_one_the_crate_has() {
    let found = |link: &str| {
        let metadata = serde_json::json!({ "losos": { "std-dependency": link } });
        let mut member = Manifest::with(&metadata);
        member.set_dependencies(
            serde_json::from_value(serde_json::json!([
                { "name": "losos-plugin", "kind": null },
                { "name": "wit-bindgen", "kind": null },
                { "name": "proptest", "kind": "dev" },
            ]))
            .unwrap(),
        );
        NoStdCheck::check(&member, &[true]).len()
    };
    assert_eq!(found("losos-plugin, the SDK, links std"), 0);
    assert_eq!(found("wit-bindgen's std feature"), 0);
    for stale in [
        "",
        " ",
        "losos, gone",
        "losos-plugins",
        "proptest, in tests",
    ] {
        assert_eq!(found(stale), 1, "{stale:?}");
    }
}

#[test]
fn std_comes_back_only_in_tests() {
    let found = |text: &str| SyntaxCheck::check(&syn::parse_file(text).unwrap(), false).len();
    assert_eq!(found("extern crate std;"), 1);
    assert_eq!(found("extern crate std as other;"), 1);
    assert_eq!(found("#[cfg(test)]\nextern crate std;"), 0);
    assert_eq!(found("extern crate alloc;"), 0);
}

#[test]
fn the_proof_builds_libraries_that_link_no_std() {
    let null = serde_json::Value::Null;
    let workspace = Workspace::new(
        "/w".into(),
        vec![
            Manifest::member("pure", "lib", &null),
            Manifest::member("tool", "bin", &null),
            Manifest::member("derive", "proc-macro", &null),
            Manifest::member(
                "server",
                "lib",
                &serde_json::json!({ "losos": { "std": "x" } }),
            ),
            Manifest::member(
                "plugin",
                "cdylib",
                &serde_json::json!({ "losos": { "std-dependency": "the SDK" } }),
            ),
        ],
    );
    let arguments = BareBuild::of(&workspace).arguments();
    assert_eq!(arguments[arguments.len() - 2..], ["-p", "pure"]);
    assert_eq!(arguments.iter().filter(|part| *part == "-p").count(), 1);
}
