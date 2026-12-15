//! `losos-app-shape` — the Helm post-renderer behind an app install.
//!
//! Helm hands it the rendered chart through the `losos-shape` plugin
//! (`modules/apps.nix`), one JSON document per line from `yq`. The rules are
//! [`losos_ctl::apps::shape`]; this file is the plumbing:
//!
//!   * the shaped documents go back to Helm on stdout;
//!   * the claims' directories are made here, owned by the app's user, since
//!     the pods mount them with `type: Directory`;
//!   * the port or the refusal goes to `--report` as JSON, since Helm drops a
//!     post-renderer's stderr.
//!
//! With `--podman` it writes a `notshared` app's Compose project instead
//! ([`losos_ctl::compose::OnDisk`]).

use clap::Parser;
use losos_ctl::apps::{render, shape, RunAs, ShapeCtx};
use losos_ctl::compose::{self, OnDisk};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(version, about = "Shape a rendered Helm chart to run on a LosOS box")]
struct Cli {
    #[arg(long)]
    release: String,
    /// notshared or shared.
    #[arg(long)]
    run_as: String,
    /// Ports the box keeps for itself, comma-separated.
    #[arg(long, default_value = "")]
    reserved: String,
    /// Ports other apps listen on, as `port=app`, comma-separated.
    #[arg(long, default_value = "")]
    taken: String,
    /// The LAN port the app is reached on, which Traefik holds. With
    /// --podman the app's containers carry the labels that route it there.
    #[arg(long)]
    front_port: Option<u16>,
    /// Where to write what the install job needs to know.
    #[arg(long)]
    report: PathBuf,
    /// Make a Podman Compose project rather than shaping for Helm.
    #[arg(long)]
    podman: bool,
    /// With --podman: stdin is the app's Compose file, not a rendered chart.
    #[arg(long, requires = "podman")]
    compose: bool,
    /// With --compose: the folder of files the app ships beside it.
    #[arg(long, requires = "compose")]
    source: Option<PathBuf>,
}

fn ports(raw: &str) -> Vec<u16> {
    raw.split(',')
        .filter_map(|p| p.trim().parse().ok())
        .collect()
}

fn taken(raw: &str) -> Vec<(u16, String)> {
    raw.split(',')
        .filter_map(|pair| {
            let (port, app) = pair.split_once('=')?;
            Some((port.trim().parse().ok()?, app.trim().to_string()))
        })
        .collect()
}

fn report(path: &Path, value: &serde_json::Value) {
    if let Err(e) = std::fs::write(path, format!("{value}\n")) {
        eprintln!("losos-app-shape: writing {}: {e}", path.display());
    }
}

fn podman(
    cli: &Cli,
    run_as: RunAs,
    ctx: &ShapeCtx,
    docs: Vec<serde_json::Value>,
) -> std::process::ExitCode {
    let fail = |why: String| {
        report(
            &cli.report,
            &serde_json::json!({ "ok": false, "refusal": why }),
        );
        eprintln!("losos-app-shape: {why}");
        std::process::ExitCode::FAILURE
    };
    let project = if cli.compose {
        let Some(doc) = docs.into_iter().next() else {
            return fail("The compose file is empty.".into());
        };
        let shipped = match cli.source.as_deref().map(compose::Tree::walk).transpose() {
            Ok(list) => list.unwrap_or_default(),
            Err(e) => return fail(format!("The app's files could not be read ({e}).")),
        };
        compose::shape_compose(doc, ctx, &shipped)
    } else {
        shape(docs, ctx).and_then(|shaped| compose::from_kube(shaped, ctx))
    };
    let project = match project {
        Ok(p) => p,
        Err(refusal) => return fail(refusal.0),
    };
    if let Err(why) = OnDisk::new(run_as, &cli.release).write(&project, cli.source.as_deref()) {
        return fail(why);
    }
    report(
        &cli.report,
        &serde_json::json!({
            "ok": true,
            "port": project.primary,
            "ports": project.ports,
            "dirs": project.dirs,
            "images": project.images,
        }),
    );
    std::process::ExitCode::SUCCESS
}

fn main() -> std::process::ExitCode {
    let cli = Cli::parse();
    let Some(run_as) = RunAs::parse(&cli.run_as) else {
        eprintln!("losos-app-shape: --run-as must be notshared or shared");
        return std::process::ExitCode::from(2);
    };

    let mut docs = Vec::new();
    for line in std::io::stdin().lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(e) => {
                eprintln!("losos-app-shape: reading the chart: {e}");
                return std::process::ExitCode::FAILURE;
            }
        };
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str::<serde_json::Value>(&line) {
            Ok(serde_json::Value::Null) => {}
            Ok(doc) => docs.push(doc),
            Err(e) => {
                eprintln!("losos-app-shape: a document that is not JSON: {e}");
                return std::process::ExitCode::FAILURE;
            }
        }
    }

    let ctx = ShapeCtx {
        release: cli.release.clone(),
        run_as,
        reserved: ports(&cli.reserved),
        taken: taken(&cli.taken),
        front_port: cli.front_port,
    };
    if cli.podman {
        return podman(&cli, run_as, &ctx, docs);
    }
    let shaped = match shape(docs, &ctx) {
        Ok(s) => s,
        Err(refusal) => {
            report(
                &cli.report,
                &serde_json::json!({ "ok": false, "refusal": refusal.0 }),
            );
            eprintln!("losos-app-shape: {refusal}");
            return std::process::ExitCode::FAILURE;
        }
    };

    let apps_root = PathBuf::from(run_as.apps_root());
    for dir in &shaped.dirs {
        if let Err(e) = OnDisk::make_owned(&apps_root, Path::new(dir), run_as.uid()) {
            let why = format!(
                "The app's folder could not be made in the {} side ({e}).",
                run_as.as_str()
            );
            report(
                &cli.report,
                &serde_json::json!({ "ok": false, "refusal": why }),
            );
            eprintln!("losos-app-shape: {why}");
            return std::process::ExitCode::FAILURE;
        }
    }

    report(
        &cli.report,
        &serde_json::json!({
            "ok": true,
            "port": shaped.primary,
            "ports": shaped.ports,
            "dirs": shaped.dirs,
        }),
    );
    let mut out = std::io::stdout().lock();
    if out.write_all(render(&shaped.docs).as_bytes()).is_err() {
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}
