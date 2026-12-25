//! The edge's side: what T3 Code starts in place of an agent.

mod config;
mod door;
mod ending;
mod lineage;
mod linked;
mod opening;
mod plain;
mod project;
mod session;
mod signals;
#[cfg(test)]
mod tests;

use std::env;
use std::process::ExitCode;

use losos_t3_core::{Agent, FilePath, Start};

use config::Config;
use ending::Ending;
use session::Session;

/// Stands in for `codex`, `claude` or `opencode`: the same streams, signals
/// and exit code, while the program itself runs on a box.
pub struct Shim;

impl Shim {
    /// Run as the program of `arguments`, the first of which is its name.
    #[must_use]
    pub fn run(mut arguments: Vec<String>) -> ExitCode {
        let program = if arguments.is_empty() {
            String::new()
        } else {
            arguments.remove(0)
        };
        if let Some(signal) = Ending::asked(&program, &arguments) {
            return signal.take();
        }
        let Some(agent) = Agent::of_program(&program) else {
            eprintln!("losos-t3-shim: call it as codex, claude or opencode");
            return ExitCode::from(64);
        };
        match Self::stand_in(agent, arguments) {
            Ok(ending) => ending.take(),
            Err(error) => {
                eprintln!("{}: {error:#}", agent.program());
                // EX_UNAVAILABLE
                ExitCode::from(69)
            }
        }
    }

    fn stand_in(agent: Agent, arguments: Vec<String>) -> anyhow::Result<Ending> {
        let config = Config::read()?;
        let version = config.version(agent);
        if let Some(version) = version.filter(|_| Agent::asks_version(&arguments)) {
            println!("{version}");
            return Ok(Ending::Code(0));
        }
        let home = FilePath::new(env::var("HOME").unwrap_or_default())?;
        let folder = env::current_dir()?;
        let start = Start::new(agent, arguments, folder.to_string_lossy().into_owned())
            .environment(Self::variables());
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        let ending = runtime.block_on(Session::run(&config, home, start));
        // A read of the standard input may never return.
        runtime.shutdown_background();
        ending
    }

    /// Those that are text. No agent reads others.
    fn variables() -> impl Iterator<Item = (String, String)> {
        env::vars_os()
            .filter_map(|(name, value)| Some((name.into_string().ok()?, value.into_string().ok()?)))
    }
}
