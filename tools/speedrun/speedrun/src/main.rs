//! speedrun: a faster VCS on chunked content addressing. No branches, no
//! staging, no `commit`: workspaces share one store, and any command in one
//! snapshots what changed. Sync sends only the chunks the far side lacks;
//! `check` runs only the suites the changes need.

#![forbid(unsafe_code)]
/// `println!` for command output. A reader that closes the pipe early
/// (`speedrun log | head`) ends the output; `println!` would panic.
macro_rules! out {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        if let Err(e) = writeln!(std::io::stdout().lock(), $($arg)*) {
            if e.kind() == std::io::ErrorKind::BrokenPipe {
                std::process::exit(0);
            }
            panic!("failed printing to stdout: {e}");
        }
    }};
}

/// `out!` into a buffer: a command that prints many lines writes them
/// with one system call instead of one per line.
macro_rules! out_to {
    ($buf:expr, $($arg:tt)*) => {{
        use std::fmt::Write as _;
        let _ = writeln!($buf, $($arg)*);
    }};
}

/// Text built with `out_to!`, written to stdout in one go.
trait PrintAll {
    fn print_all(&self);
}

impl PrintAll for str {
    fn print_all(&self) {
        use std::io::Write as _;
        if let Err(e) = std::io::stdout().lock().write_all(self.as_bytes()) {
            if e.kind() == std::io::ErrorKind::BrokenPipe {
                std::process::exit(0);
            }
            panic!("failed printing to stdout: {e}");
        }
    }
}

mod bundle;
mod cache;
mod checkrun;
mod cmd;
mod error;
mod git;
mod http;
mod mirror;
mod mirror_cmd;
mod prelude;
mod repo;
mod sync;
mod watch;

use clap::Parser;
use tracing_subscriber::EnvFilter;

use cmd::Cli;
use error::Result;
use repo::{FsStore, Repo};

impl Repo {
    /// The repository around the current directory, with its store.
    pub(crate) fn open_current() -> Result<(Repo, FsStore)> {
        let repo = Repo::discover(&std::env::current_dir()?)?;
        let store = repo.store();
        Ok((repo, store))
    }
}

fn main() -> miette::Result<()> {
    miette::set_panic_hook();
    // Parse first: --version/--help and clap errors exit inside
    // parse, before paying for logging setup they never use. And
    // skip EnvFilter parsing when RUST_LOG is unset: a plain INFO
    // max-level is the same filter this binary defaults to, minus
    // the cold parse (measured ~50µs and a strand of first-touch
    // pages per invocation).
    let cli = Cli::parse();
    if std::env::var_os("RUST_LOG").is_some_and(|v| !v.is_empty()) {
        let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
        tracing_subscriber::fmt()
            .with_env_filter(filter)
            .with_writer(std::io::stderr)
            .without_time()
            .with_target(false)
            .try_init()
            .ok();
    } else {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::INFO)
            .with_writer(std::io::stderr)
            .without_time()
            .with_target(false)
            .try_init()
            .ok();
    }
    cli.run().map_err(miette::Report::new)
}
