use super::*;

struct Sample;

impl Sample {
    fn targets(files: &[(&str, &str)]) -> Vec<Target> {
        let paths = files.iter().map(|(path, _)| (*path).to_string()).collect();
        let manifests: Vec<_> = files
            .iter()
            .filter(|(path, _)| path.ends_with("Cargo.toml"))
            .map(|(path, text)| ((*path).to_string(), (*text).to_string()))
            .collect();
        Crates::read(&manifests, &paths).targets()
    }
}

#[test]
fn a_workspace_s_crates_know_each_other_by_the_names_code_uses() {
    let crates = Sample::targets(&[
        ("Cargo.toml", "[workspace.package]\nedition = \"2024\""),
        (
            "app/Cargo.toml",
            "[package]\nname = \"my-app\"\nedition.workspace = true\n\
             [features]\nfast = []\n\
             [dependencies]\nshort = { package = \"long-name\", path = \"../lib\" }\nserde = \"1\"",
        ),
        ("app/src/main.rs", ""),
        ("app/tests/whole.rs", ""),
        ("app/tests/shared/mod.rs", ""),
        (
            "lib/Cargo.toml",
            "[package]\nname = \"long-name\"\nedition = \"2021\"",
        ),
        ("lib/src/lib.rs", ""),
    ]);
    let files: Vec<_> = crates.iter().map(|one| one.file().as_str()).collect();
    assert_eq!(
        files,
        ["app/src/main.rs", "app/tests/whole.rs", "lib/src/lib.rs"]
    );
    assert_eq!(*crates[0].needs(), [("short".to_string(), 2)]);
    assert_eq!(crates[0].edition(), "2024");
    assert_eq!(crates[2].edition(), "2021");
    assert_eq!(*crates[0].features(), ["fast"]);
}

#[test]
fn a_package_at_the_top_uses_its_own_library() {
    let crates = Sample::targets(&[
        (
            "Cargo.toml",
            "[package]\nname = \"one\"\n[lib]\nname = \"other\"\npath = \"code.rs\"",
        ),
        ("code.rs", ""),
        ("src/main.rs", ""),
    ]);
    assert_eq!(crates[0].name(), "other");
    assert_eq!(crates[0].edition(), "2015");
    assert_eq!(*crates[1].needs(), [("other".to_string(), 0)]);
}

#[test]
fn a_file_that_is_not_toml_is_no_crate() {
    let crates = Sample::targets(&[("Cargo.toml", "{"), ("src/lib.rs", "")]);
    assert!(crates.is_empty());
}
