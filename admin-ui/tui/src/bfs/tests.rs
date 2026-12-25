use super::*;

#[test]
fn edge_is_exactly_true_or_false() {
    assert_eq!(parse_edge("true"), Ok(true));
    assert_eq!(parse_edge("false"), Ok(false));
    for bad in ["yes", "no", "TRUE", "False", "1", "0", "", " true"] {
        let e = parse_edge(bad).unwrap_err();
        assert!(e.contains("true") && e.contains("false"), "{bad}: {e}");
    }
}

#[test]
fn the_default_is_the_installer_with_the_edge() {
    assert_eq!(attr(DEFAULT_EDGE), EDGE_ATTR);
    assert_eq!(attr(false), EDGELESS_ATTR);
}

#[test]
fn build_args_pick_the_installer() {
    assert_eq!(
        build_args(true, DEFAULT_FLAKE, None),
        [
            "build",
            "github:dasmatus/losos#nixosConfigurations.iso.config.system.build.isoImage",
            "--print-out-paths",
            "-L",
            "--no-link"
        ]
    );
    let a = build_args(false, ".", Some("result-edgeless"));
    assert_eq!(
        a[1],
        ".#nixosConfigurations.iso-edgeless.config.system.build.isoImage"
    );
    assert_eq!(a[a.len() - 2..], ["--out-link", "result-edgeless"]);
    assert!(!a.contains(&"--no-link".to_string()));
}

#[test]
fn bfs_is_losos_bfs() {
    let v = |a: &[&str]| a.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
    assert_eq!(
        as_subcommand(v(&["/usr/bin/bfs", "--edge", "false"])),
        v(&["losos", "bfs", "--edge", "false"])
    );
    assert_eq!(as_subcommand(v(&["bfs.exe"])), v(&["losos", "bfs"]));
    assert_eq!(
        as_subcommand(v(&["losos", "hosts"])),
        v(&["losos", "hosts"])
    );
}

#[test]
fn the_container_build_is_pinned_and_keeps_its_store() {
    assert!(IMAGE.contains("@sha256:"));
    let a = Engine::container_args(IMAGE, false, DEFAULT_FLAKE, None, "/home/me/isos");
    assert_eq!(a[..3], ["run", "--rm", "-v"]);
    assert!(a.contains(&"losos-bfs-nix:/nix".to_string()));
    assert!(a.contains(&"/home/me/isos:/out:Z".to_string()));
    assert!(a.contains(&IMAGE.to_string()));
    assert_eq!(
        a.last().unwrap(),
        "github:dasmatus/losos#nixosConfigurations.iso-edgeless.config.system.build.isoImage"
    );
    let local = Engine::container_args(IMAGE, true, ".", Some("/src/losos"), "/o");
    assert!(local.contains(&"/src/losos:/src:ro,Z".to_string()));
    assert!(local
        .last()
        .unwrap()
        .starts_with("path:/src#nixosConfigurations.iso.config"));
}

#[test]
fn local_flakes_are_mounted() {
    assert!(is_local(".") && is_local("/x") && is_local("path:/x"));
    assert!(!is_local(DEFAULT_FLAKE) && !is_local("git+https://example/x"));
}

#[test]
fn podman_comes_before_docker() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().display().to_string();
    assert_eq!(Engine::find_engine(None, Some(&path)), None);
    std::fs::write(dir.path().join("docker"), "").unwrap();
    assert!(Engine::find_engine(None, Some(&path))
        .unwrap()
        .ends_with("/docker"));
    std::fs::write(dir.path().join("podman"), "").unwrap();
    assert!(Engine::find_engine(None, Some(&path))
        .unwrap()
        .ends_with("/podman"));
    assert_eq!(
        Engine::find_engine(Some("nerdctl"), Some(&path)).as_deref(),
        Some("nerdctl")
    );
}

#[test]
fn the_flag_outranks_the_environment() {
    assert_eq!(flake(None, None), DEFAULT_FLAKE);
    assert_eq!(flake(None, Some("")), DEFAULT_FLAKE);
    assert_eq!(flake(None, Some("path:/src")), "path:/src");
    assert_eq!(flake(Some("."), Some("path:/src")), ".");
}

#[test]
fn dry_run_quotes_words_that_need_a_shell() {
    assert_eq!(quote("nix"), "nix");
    assert_eq!(
        quote("github:dasmatus/losos#iso"),
        "github:dasmatus/losos#iso"
    );
    assert_eq!(quote("a b"), "'a b'");
    assert_eq!(quote("it's"), r"'it'\''s'");
}
