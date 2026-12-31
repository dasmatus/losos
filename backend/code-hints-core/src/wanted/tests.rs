use super::*;

#[test]
fn a_server_is_given_its_code_and_what_ties_it_together() {
    assert!(Speaks::Rust.reads("backend/src/lib.rs"));
    assert!(Speaks::Rust.reads("Cargo.toml"));
    assert!(Speaks::Script.reads("app/tsconfig.build.json"));
    assert!(Speaks::Script.reads("app/page.tsx"));
    assert!(Speaks::Python.reads("tools/run.py"));
}

#[test]
fn a_server_is_given_nothing_else() {
    for path in [
        "README.md",
        "Cargo.lock",
        "app/page.ts",
        "rs",
        "src/lib.rs/x",
    ] {
        assert!(!Speaks::Rust.reads(path), "{path}");
    }
    assert!(!Speaks::Script.reads("app/tsconfig.txt"));
}

#[test]
fn a_language_without_a_server_is_none() {
    assert_eq!(Speaks::read("rust"), Some(Speaks::Rust));
    assert_eq!(Speaks::read("cobol"), None);
}
