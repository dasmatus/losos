//! `losos bfs` (and the `bfs` program): build the LosOS installer from
//! source, with or without the edge.
//!
//! `--edge true` (the default) builds the installer whose boxes can use an
//! edge: `nixosConfigurations.iso`. `--edge false` builds the edgeless one,
//! `nixosConfigurations.iso-edgeless`, whose boxes need no edge to unlock or
//! to run (modules/edgeless.nix). Nix downloads the source itself: the flake
//! is `github:dasmatus/losos` unless `--flake` or `LOSOS_BFS_FLAKE` names
//! another. Needs no box and no sign-in.
//!
//! By default the build runs in a container, so it is the same build on
//! every machine whatever its own Nix looks like: the pinned `nixos/nix`
//! image ([`IMAGE`]) under podman, or docker where podman is missing, with
//! the image's `/nix` on a named volume ([`STORE_VOLUME`]) so a second build
//! reuses the first one's downloads. The finished ISO is copied out to
//! `--out-dir`. `--no-container` builds with the machine's own `nix`.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command as Process, Stdio};

use crate::commands::Io;
use crate::problem::{Problem, Result};
use crate::tr;

/// The published source, which `nix build` fetches.
pub const DEFAULT_FLAKE: &str = "github:dasmatus/losos";
/// What `--edge` is when it is not given.
pub const DEFAULT_EDGE: bool = true;
/// The image the container build runs in: Nix 2.35.6, pinned by digest so
/// a re-tagged image cannot change what builds. `LOSOS_BFS_IMAGE` overrides.
pub const IMAGE: &str = "docker.io/nixos/nix:2.35.6@sha256:b49cb33f3a7e5cf3933ad8774529de0e3807ec5cf54987aa7ccdfb49f2fc55ed";
/// The named volume that keeps the container's Nix store between builds.
pub const STORE_VOLUME: &str = "losos-bfs-nix";
/// The engines tried, in order.
pub const ENGINES: [&str; 2] = ["podman", "docker"];
/// What the container runs: `$1` is the flake attribute. Prints each ISO's
/// path under `/out`.
pub const CONTAINER_SCRIPT: &str = "set -eu; out=$(nix --extra-experimental-features 'nix-command flakes' build \"$1\" --print-out-paths -L --no-link); for f in \"$out\"/iso/*.iso; do cp \"$f\" /out/; echo \"/out/${f##*/}\"; done";

/// The installer whose boxes can use an edge.
pub const EDGE_ATTR: &str = "nixosConfigurations.iso.config.system.build.isoImage";
/// The edgeless installer.
pub const EDGELESS_ATTR: &str = "nixosConfigurations.iso-edgeless.config.system.build.isoImage";

/// Started as `bfs` (the link the package installs beside `losos`), the
/// arguments are `losos bfs`'s: `bfs --edge false` is `losos bfs --edge false`.
#[must_use]
pub fn as_subcommand(mut args: Vec<String>) -> Vec<String> {
    let started_as = args
        .first()
        .map(std::path::Path::new)
        .and_then(|p| p.file_stem())
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    if started_as == "bfs" {
        args[0] = "losos".to_string();
        args.insert(1, "bfs".to_string());
    }
    args
}

/// `--edge`'s value: exactly `true` or `false`.
///
/// # Errors
/// Anything else, with the value named, for clap to print.
pub fn parse_edge(s: &str) -> std::result::Result<bool, String> {
    match s {
        "true" => Ok(true),
        "false" => Ok(false),
        other => Err(tr!("tui.bfs.badEdge", value = other)),
    }
}

/// The flake attribute for `edge`.
#[must_use]
pub fn attr(edge: bool) -> &'static str {
    if edge {
        EDGE_ATTR
    } else {
        EDGELESS_ATTR
    }
}

/// `nix`'s arguments, without the program's name.
#[must_use]
pub fn build_args(edge: bool, flake: &str, out_link: Option<&str>) -> Vec<String> {
    let mut args = vec![
        "build".to_string(),
        format!("{flake}#{}", attr(edge)),
        "--print-out-paths".to_string(),
        "-L".to_string(),
    ];
    match out_link {
        Some(path) => {
            args.push("--out-link".to_string());
            args.push(path.to_string());
        }
        None => args.push("--no-link".to_string()),
    }
    args
}

/// A flake on this machine's disk rather than a URL nix fetches.
#[must_use]
pub fn is_local(flake: &str) -> bool {
    flake.starts_with('/') || flake.starts_with('.') || flake.starts_with("path:")
}

/// The engine to use: `LOSOS_BFS_ENGINE` when set, else the first of
/// [`ENGINES`] found on `path` (a `PATH` value).
#[must_use]
pub fn find_engine(forced: Option<&str>, path: Option<&str>) -> Option<String> {
    if let Some(f) = forced.filter(|f| !f.trim().is_empty()) {
        return Some(f.to_string());
    }
    let path = path?;
    ENGINES.iter().find_map(|name| {
        std::env::split_paths(path)
            .map(|dir| dir.join(name))
            .find(|p| p.is_file())
            .map(|p| p.display().to_string())
    })
}

/// The engine's arguments, without its name: one throwaway container of
/// `image` with the store volume, `out_dir` at `/out`, and a local flake
/// (`local_src`, absolute) read-only at `/src`.
#[must_use]
pub fn container_args(
    image: &str,
    edge: bool,
    flake: &str,
    local_src: Option<&str>,
    out_dir: &str,
) -> Vec<String> {
    let mut args: Vec<String> = ["run", "--rm", "-v"]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    args.push(format!("{STORE_VOLUME}:/nix"));
    args.push("-v".to_string());
    args.push(format!("{out_dir}:/out:Z"));
    let flake = match local_src {
        Some(src) => {
            args.push("-v".to_string());
            args.push(format!("{src}:/src:ro,Z"));
            "path:/src".to_string()
        }
        None => flake.to_string(),
    };
    args.extend([
        image.to_string(),
        "sh".to_string(),
        "-c".to_string(),
        CONTAINER_SCRIPT.to_string(),
        "bfs".to_string(),
        format!("{flake}#{}", attr(edge)),
    ]);
    args
}

/// Which flake: the flag, then `LOSOS_BFS_FLAKE`, then the published one.
#[must_use]
pub fn flake(flag: Option<&str>, env: Option<&str>) -> String {
    flag.or(env.filter(|v| !v.trim().is_empty()))
        .unwrap_or(DEFAULT_FLAKE)
        .to_string()
}

/// What `losos bfs` was asked for.
#[derive(Debug, Clone)]
pub struct Request {
    /// `--edge`: `true` builds the installer whose boxes can use an edge.
    pub edge: bool,
    pub flake: Option<String>,
    pub out_link: Option<String>,
    pub out_dir: Option<String>,
    pub no_container: bool,
    pub dry_run: bool,
}

impl Default for Request {
    fn default() -> Self {
        Request {
            edge: DEFAULT_EDGE,
            flake: None,
            out_link: None,
            out_dir: None,
            no_container: false,
            dry_run: false,
        }
    }
}

/// Run it.
///
/// # Errors
/// Nix or a container engine missing, or the build failing (exit 1).
pub fn run(io: &mut Io, req: &Request) -> Result<u8> {
    let flake = flake(
        req.flake.as_deref(),
        io.env.get("LOSOS_BFS_FLAKE").map(String::as_str),
    );
    let which = if req.edge {
        tr!("tui.bfs.withEdge")
    } else {
        tr!("tui.bfs.edgeless")
    };
    let _ = writeln!(
        io.out,
        "{}",
        tr!("tui.bfs.building", which = which, flake = &flake)
    );
    let (program, args, out_dir) = if req.no_container {
        let nix = io
            .env
            .get("LOSOS_NIX")
            .filter(|v| !v.trim().is_empty())
            .cloned()
            .unwrap_or_else(|| "nix".to_string());
        (
            nix,
            build_args(req.edge, &flake, req.out_link.as_deref()),
            None,
        )
    } else {
        let engine = find_engine(
            io.env.get("LOSOS_BFS_ENGINE").map(String::as_str),
            io.env.get("PATH").map(String::as_str),
        )
        .ok_or_else(|| {
            Problem::new("losos::bfs", tr!("tui.bfs.noEngine")).help(tr!("tui.bfs.noEngineHelp"))
        })?;
        let image = io
            .env
            .get("LOSOS_BFS_IMAGE")
            .filter(|v| !v.trim().is_empty())
            .cloned()
            .unwrap_or_else(|| IMAGE.to_string());
        let out_dir = absolute(req.out_dir.as_deref().unwrap_or("."));
        let local =
            is_local(&flake).then(|| absolute(flake.strip_prefix("path:").unwrap_or(&flake)));
        let args = container_args(&image, req.edge, &flake, local.as_deref(), &out_dir);
        (engine, args, Some(out_dir))
    };
    if req.dry_run {
        let shown: Vec<String> = std::iter::once(short(&program))
            .chain(args.iter().map(String::as_str))
            .map(quote)
            .collect();
        let _ = writeln!(io.out, "{}", shown.join(" "));
        return Ok(0);
    }
    if let Some(dir) = &out_dir {
        let _ = std::fs::create_dir_all(dir);
    }
    let mut child = Process::new(&program)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| {
            let why = e.to_string();
            if req.no_container {
                Problem::new(
                    "losos::bfs",
                    tr!("tui.bfs.noNix", nix = &program, why = why),
                )
            } else {
                Problem::new("losos::bfs", tr!("tui.bfs.noEngine"))
                    .help(tr!("tui.bfs.noEngineHelp"))
            }
        })?;
    let mut last = None;
    if let Some(out) = child.stdout.take() {
        for line in BufReader::new(out).lines().map_while(std::io::Result::ok) {
            let line = line.trim();
            if line.starts_with("/nix/store/") {
                last = Some(line.to_string());
            } else if let (Some(name), Some(dir)) = (line.strip_prefix("/out/"), &out_dir) {
                last = Some(format!("{}/{name}", dir.trim_end_matches('/')));
            }
        }
    }
    let status = child.wait().map_err(|e| {
        Problem::new(
            "losos::bfs",
            tr!("tui.bfs.noNix", nix = &program, why = e.to_string()),
        )
    })?;
    if !status.success() {
        let code = status
            .code()
            .map_or_else(|| "?".to_string(), |c| c.to_string());
        return Err(Problem::new(
            "losos::bfs",
            tr!("tui.bfs.failed", code = code),
        ));
    }
    match last {
        Some(path) => {
            let _ = writeln!(io.out, "{}", tr!("tui.bfs.done", path = path));
            Ok(0)
        }
        None => Err(Problem::new("losos::bfs", tr!("tui.bfs.noPath"))),
    }
}

/// The program's file name, for the dry run's line.
fn short(program: &str) -> &str {
    std::path::Path::new(program)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(program)
}

/// `s` as one word of a shell command line, single-quoted when it needs it.
fn quote(s: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "-_./:=@#+,{}".contains(c);
    if !s.is_empty() && s.chars().all(plain) {
        s.to_string()
    } else {
        format!("'{}'", s.replace('\'', "'\\''"))
    }
}

/// `p` from the current directory, so the engine mounts what was meant.
fn absolute(p: &str) -> String {
    let path = std::path::Path::new(p);
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|d| d.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    };
    let s = abs.display().to_string();
    s.strip_suffix("/.").map(str::to_string).unwrap_or(s)
}

#[cfg(test)]
mod tests {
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
        let a = container_args(IMAGE, false, DEFAULT_FLAKE, None, "/home/me/isos");
        assert_eq!(a[..3], ["run", "--rm", "-v"]);
        assert!(a.contains(&"losos-bfs-nix:/nix".to_string()));
        assert!(a.contains(&"/home/me/isos:/out:Z".to_string()));
        assert!(a.contains(&IMAGE.to_string()));
        assert_eq!(
            a.last().unwrap(),
            "github:dasmatus/losos#nixosConfigurations.iso-edgeless.config.system.build.isoImage"
        );
        let local = container_args(IMAGE, true, ".", Some("/src/losos"), "/o");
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
        assert_eq!(find_engine(None, Some(&path)), None);
        std::fs::write(dir.path().join("docker"), "").unwrap();
        assert!(find_engine(None, Some(&path)).unwrap().ends_with("/docker"));
        std::fs::write(dir.path().join("podman"), "").unwrap();
        assert!(find_engine(None, Some(&path)).unwrap().ends_with("/podman"));
        assert_eq!(
            find_engine(Some("nerdctl"), Some(&path)).as_deref(),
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
}
