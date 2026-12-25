use super::super::*;
use alloc::vec;

fn changed(path: &str, mode: &str) -> ChangedPath {
    ChangedPath {
        path: path.into(),
        mode: mode.into(),
    }
}

#[test]
fn git_diff_raw_output_is_read_path_by_path() {
    let raw = ":100644 100644 aaaa bbbb M\0modules/overrides.nix\0\
               :000000 100644 0000 cccc A\0modules/evil file.nix\0";
    assert_eq!(
        Changes::from_raw_z(raw).unwrap(),
        Changes(vec![
            changed("modules/overrides.nix", "100644"),
            changed("modules/evil file.nix", "100644"),
        ])
    );
    assert_eq!(Changes::from_raw_z("").unwrap(), Changes::default());
    assert!(Changes::from_raw_z(":100644 100644 a b M\0").is_err());
}

#[test]
fn only_the_overrides_file_may_change() {
    let ok = Changes(vec![changed("modules/overrides.nix", "100644")]);
    assert_eq!(ok.refusal(), None);
    assert_eq!(Changes::default().refusal(), None);
    let flake = Changes(vec![
        changed("modules/overrides.nix", "100644"),
        changed("flake.nix", "100644"),
        changed("modules/daemon.nix", "100644"),
    ]);
    assert_eq!(
        flake.refusal().as_deref(),
        Some("it changes flake.nix and 1 more, and only modules/overrides.nix may change from LosOS Repos")
    );
}

#[test]
fn the_overrides_file_must_stay_a_regular_file() {
    for mode in ["120000", "100755", "160000", "000000"] {
        let c = Changes(vec![changed("modules/overrides.nix", mode)]);
        assert!(c.refusal().is_some(), "{mode}");
    }
}
