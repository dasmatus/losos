use super::Build;
use alloc::string::{String, ToString};
use serde_json::{json, Map, Value};

fn with(pairs: &[(&str, &str)]) -> Map<String, Value> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_string(), json!(value)))
        .collect()
}

#[test]
fn a_build_names_one_output_and_one_artifact() {
    let build = Build::from(&with(&[])).unwrap();
    assert_eq!(
        (build.installable.as_str(), build.name.as_str()),
        (".#default", "nix-build")
    );
    let build = Build::from(&with(&[
        ("flake", ".#packages.x86_64-linux.site"),
        ("name", "site"),
    ]))
    .unwrap();
    assert!(build.script().contains("-- '.#packages.x86_64-linux.site'"));
    assert_eq!(build.folder(), ".losos-nix/site");
    for bad in ["--impure", ".#a; rm -rf /", ".#a b", "'x'", "$(id)"] {
        assert!(Build::from(&with(&[("flake", bad)])).is_err(), "{bad}");
    }
    assert!(Build::from(&with(&[("name", "../up")])).is_err());
}
