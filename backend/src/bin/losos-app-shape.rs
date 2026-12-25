//! `losos-app-shape` — shapes an app's Compose file for the install job.
//!
//! The job (`modules/apps/`) hands it the Compose file as one JSON line
//! on stdin. [`Project::shape`] applies the rules and [`OnDisk`] writes the
//! stack the job deploys. The port or the refusal goes to `--report` as JSON.

use clap::Parser;
use losos_ctl::apps::{RunAs, ShapeCtx};
use losos_ctl::compose::{OnDisk, Project, SourceFolder, Stack, Tree};
use serde_json::{json, Value};
use std::io::Read;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(version, about = "Shape an app's Compose file to run on a LosOS box")]
struct Cli {
    #[arg(long)]
    release: String,
    /// The account the app runs as: notshared, shared or kindashared.
    #[arg(long)]
    run_as: String,
    /// Ports the box keeps for itself, comma-separated.
    #[arg(long, default_value = "")]
    reserved: String,
    /// Ports other apps listen on, as `port=app`, comma-separated.
    #[arg(long, default_value = "")]
    taken: String,
    /// The uid of the account's Docker daemon, which reaches the app's data.
    #[arg(long)]
    daemon_uid: u32,
    /// Where to write what the install job needs to know.
    #[arg(long)]
    report: PathBuf,
    /// The folder of files the app ships beside its Compose file.
    #[arg(long)]
    source: Option<PathBuf>,
}

impl Cli {
    /// Every port in a comma-separated list.
    fn reserved_ports(&self) -> Vec<u16> {
        self.reserved
            .split(',')
            .filter_map(|p| p.trim().parse().ok())
            .collect()
    }

    /// Every `port=app` pair in a comma-separated list.
    fn taken_ports(&self) -> Vec<(u16, String)> {
        self.taken
            .split(',')
            .filter_map(|pair| {
                let (port, app) = pair.split_once('=')?;
                Some((port.trim().parse().ok()?, app.trim().to_string()))
            })
            .collect()
    }

    /// Write `value` where the job reads it.
    fn report(&self, value: &Value) {
        if let Err(e) = std::fs::write(&self.report, format!("{value}\n")) {
            eprintln!("losos-app-shape: writing {}: {e}", self.report.display());
        }
    }

    /// Report a refusal and fail.
    fn fail(&self, why: &str) -> ExitCode {
        self.report(&json!({ "ok": false, "refusal": why }));
        eprintln!("losos-app-shape: {why}");
        ExitCode::FAILURE
    }

    /// Shape the Compose file on stdin and write the project.
    fn run(&self) -> ExitCode {
        let Some(run_as) = RunAs::parse(&self.run_as) else {
            eprintln!("losos-app-shape: --run-as must be notshared, shared or kindashared");
            return ExitCode::from(2);
        };
        let mut text = String::new();
        if let Err(e) = std::io::stdin().lock().read_to_string(&mut text) {
            return self.fail(&format!("The compose file could not be read ({e})."));
        }
        let doc = match serde_json::from_str::<Value>(text.trim()) {
            Ok(Value::Null) => return self.fail("The compose file is empty."),
            Ok(doc) => doc,
            Err(e) => return self.fail(&format!("The compose file is not JSON ({e}).")),
        };
        let shipped = match self.source.as_deref().map(Tree::walk).transpose() {
            Ok(list) => list.unwrap_or_default(),
            Err(e) => return self.fail(&format!("The app's files could not be read ({e}).")),
        };
        let ctx = ShapeCtx::build()
            .release(self.release.clone())
            .run_as(run_as)
            .reserved(self.reserved_ports())
            .taken(self.taken_ports())
            .done();
        let project = match Project::shape(doc, &ctx, &shipped) {
            Ok(p) => p,
            Err(refusal) => return self.fail(refusal.value()),
        };
        let source = self.source.as_deref();
        let folder = source.map(SourceFolder::new);
        let stack = match Stack::build(&project, run_as, &self.release, folder.as_ref()) {
            Ok(stack) => stack,
            Err(refusal) => return self.fail(refusal.value()),
        };
        let disk = OnDisk::new(run_as, &self.release, Some(self.daemon_uid));
        if let Err(why) = disk.write(&project, &stack, source) {
            return self.fail(&why);
        }
        self.report(&json!({
            "ok": true,
            "port": project.primary(),
        }));
        ExitCode::SUCCESS
    }
}

fn main() -> ExitCode {
    Cli::parse().run()
}
