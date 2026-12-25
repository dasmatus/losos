//! `losos bfs`: build the installer from source, with or without the edge,
//! run against a fake `nix` (`LOSOS_NIX`) or a fake container engine
//! (`LOSOS_BFS_ENGINE`) so nothing is downloaded.

use std::path::Path;

use crate::common::Client;

/// A `nix` that records its arguments in `args` beside it, prints `out`
/// and exits with `code`.
fn fake_nix(dir: &Path, out: &str, code: i32) -> String {
    let path = dir.join("nix");
    let log = dir.join("args");
    std::fs::write(
        &path,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$@\" > '{}'\nprintf '%s\\n' '{out}'\nexit {code}\n",
            log.display()
        ),
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    path.display().to_string()
}

fn podman() -> Client {
    let mut c = Client::new();
    c.set("LOSOS_BFS_ENGINE", "podman");
    c
}

#[test]
fn the_default_builds_the_installer_with_the_edge_in_a_pinned_container() {
    let r = podman().run(&["bfs", "--dry-run"], "");
    assert_eq!(r.code(), 0, "{}", *r.err());
    assert!(r.out().contains("edge-capable"), "{}", r.out());
    assert!(
        r.out().contains("podman run --rm -v losos-bfs-nix:/nix"),
        "{}",
        r.out()
    );
    assert!(
        r.out().contains("docker.io/nixos/nix:2.35.6@sha256:"),
        "{}",
        r.out()
    );
    assert!(
        r.out()
            .contains("github:dasmatus/losos#nixosConfigurations.iso.config.system.build.isoImage"),
        "{}",
        r.out()
    );
}

#[test]
fn no_container_builds_with_this_machines_nix() {
    let r = Client::new().run(&["bfs", "--no-container", "--dry-run"], "");
    assert_eq!(r.code(), 0, "{}", *r.err());
    assert!(
        r.out().contains(
            "nix build github:dasmatus/losos#nixosConfigurations.iso.config.system.build.isoImage"
        ),
        "{}",
        r.out()
    );
}

#[test]
fn no_engine_says_what_to_install() {
    let mut c = Client::new();
    c.set("PATH", "/nonexistent");
    let r = c.run(&["bfs"], "");
    assert_eq!(r.code(), 1);
    assert!(
        r.err().contains("podman") && r.err().contains("--no-container"),
        "{}",
        r.err()
    );
}

#[test]
fn edge_false_builds_the_edgeless_installer() {
    let r = podman().run(&["bfs", "--edge", "false", "--dry-run"], "");
    assert_eq!(r.code(), 0, "{}", *r.err());
    assert!(r.out().contains("edgeless"), "{}", r.out());
    assert!(
        r.out().contains("#nixosConfigurations.iso-edgeless."),
        "{}",
        r.out()
    );
    let r = podman().run(&["bfs", "--edge=true", "--dry-run"], "");
    assert!(
        r.out().contains("#nixosConfigurations.iso.config"),
        "{}",
        r.out()
    );
}

#[test]
fn a_container_build_copies_the_iso_out() {
    let dir = tempfile::tempdir().unwrap();
    // The fake engine prints what the container's script prints.
    let engine = fake_nix(dir.path(), "/out/losos-installer-edgeless.iso", 0);
    let out = dir.path().join("isos");
    let mut c = Client::new();
    c.set("LOSOS_BFS_ENGINE", &engine);
    let r = c.run(
        &["bfs", "--edge", "false", "--out-dir", out.to_str().unwrap()],
        "",
    );
    assert_eq!(r.code(), 0, "{}", *r.err());
    assert!(
        r.out().contains(&format!(
            "ISO: {}/losos-installer-edgeless.iso",
            out.display()
        )),
        "{}",
        r.out()
    );
    let args = std::fs::read_to_string(dir.path().join("args")).unwrap();
    assert!(
        args.contains(&format!("{}:/out:Z", out.display())),
        "{args}"
    );
    assert!(
        args.ends_with("iso-edgeless.config.system.build.isoImage\n"),
        "{args}"
    );
}

#[test]
fn anything_but_a_boolean_is_a_usage_error() {
    for bad in ["maybe", "yes", "1", "TRUE"] {
        let r = Client::new().run(&["bfs", "--edge", bad], "");
        assert_eq!(r.code(), 2, "{bad}: {}{}", *r.out(), *r.err());
        assert!(r.err().contains(bad), "{bad}: {}", r.err());
        assert!(
            r.err().contains("true") && r.err().contains("false"),
            "{}",
            r.err()
        );
    }
    let r = Client::new().run(&["bfs", "--edge"], "");
    assert_eq!(r.code(), 2, "{}", *r.err());
}

#[test]
fn the_flake_flag_outranks_the_environment() {
    let mut c = Client::new();
    c.set("LOSOS_BFS_FLAKE", "github:someone/losos");
    let r = c.run(&["bfs", "--no-container", "--dry-run"], "");
    assert!(
        r.out().contains("nix build github:someone/losos#"),
        "{}",
        r.out()
    );
    let r = c.run(&["bfs", "--no-container", "--flake", ".", "--dry-run"], "");
    assert!(r.out().contains("nix build .#"), "{}", r.out());
    // In a container a local flake is mounted read-only at /src.
    c.set("LOSOS_BFS_ENGINE", "podman");
    let r = c.run(&["bfs", "--flake", "/src/losos", "--dry-run"], "");
    assert!(r.out().contains("/src/losos:/src:ro,Z"), "{}", r.out());
    assert!(r.out().contains("path:/src#"), "{}", r.out());
}

#[test]
fn a_build_prints_the_iso_it_made() {
    let dir = tempfile::tempdir().unwrap();
    let nix = fake_nix(dir.path(), "/nix/store/abc-losos-installer-edgeless.iso", 0);
    let mut c = Client::new();
    c.set("LOSOS_NIX", &nix);
    let r = c.run(
        &[
            "bfs",
            "--no-container",
            "--edge",
            "false",
            "--out-link",
            "result-edgeless",
        ],
        "",
    );
    assert_eq!(r.code(), 0, "{}", *r.err());
    assert!(
        r.out()
            .contains("ISO: /nix/store/abc-losos-installer-edgeless.iso"),
        "{}",
        r.out()
    );
    let args = std::fs::read_to_string(dir.path().join("args")).unwrap();
    assert!(args.contains("iso-edgeless"), "{args}");
    assert!(args.contains("--out-link\nresult-edgeless"), "{args}");
}

#[test]
fn a_failed_build_says_how_it_ended() {
    let dir = tempfile::tempdir().unwrap();
    let nix = fake_nix(dir.path(), "", 3);
    let mut c = Client::new();
    c.set("LOSOS_NIX", &nix);
    let r = c.run(&["bfs", "--no-container"], "");
    assert_eq!(r.code(), 1);
    assert!(r.err().contains("exit 3"), "{}", r.err());
}

#[test]
fn no_nix_is_a_clear_error() {
    let mut c = Client::new();
    c.set("LOSOS_NIX", "/nonexistent/nix");
    let r = c.run(&["bfs", "--no-container"], "");
    assert_eq!(r.code(), 1);
    assert!(r.err().contains("nixos.org/download"), "{}", r.err());
}

#[test]
fn help_names_the_flag_and_its_default() {
    let r = Client::new().run(&["bfs", "--help"], "");
    assert_eq!(r.code(), 0, "{}", *r.err());
    assert!(r.out().contains("--edge"), "{}", r.out());
    assert!(r.out().contains("default: true"), "{}", r.out());
    assert!(r.out().contains("--no-container"), "{}", r.out());
}

#[test]
fn out_link_is_for_builds_without_a_container() {
    let r = podman().run(&["bfs", "--out-link", "x", "--dry-run"], "");
    assert_eq!(r.code(), 2, "{}", *r.err());
}
