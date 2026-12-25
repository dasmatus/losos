//! `losos self-update`: replace this executable with a published release,
//! after checking that the download is the one that was published.

pub mod install;
pub mod key;
pub mod release;

use std::io::Write;
use std::path::Path;

use install::{Agent, Download, Install};
use release::{Machine, Release};

use crate::commands::Io;
use crate::problem::Problem;

/// What the command was asked to do.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(build)]
pub struct Options {
    check: bool,
    tag: Option<String>,
    force: bool,
}

/// The self-update command.
pub struct SelfUpdate;

pub use SelfUpdate as Update;

impl SelfUpdate {
    /// # Errors
    /// Always on wasm32: the browser build has no executable to replace.
    #[cfg(target_arch = "wasm32")]
    pub fn run(_io: &mut Io, _opts: &Options) -> Result<u8, Problem> {
        Err(Problem::new(
            "losos::self_update::unsupported",
            "self-update is not available in the browser build",
        ))
    }

    /// # Errors
    /// When the running executable cannot be found or the update fails.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn run(io: &mut Io, opts: &Options) -> Result<u8, Problem> {
        let api_base = io
            .env()
            .get("LOSOS_SELF_UPDATE_API")
            .cloned()
            .unwrap_or_else(|| Release::api_base().to_string());
        let exe = std::env::current_exe().map_err(|error| {
            Problem::new(
                "losos::self_update::exe",
                format!("could not find the running losos executable: {error}"),
            )
        })?;
        SelfUpdate::run_with_paths(io, opts, &api_base, crate::VERSION, &exe, &Machine::this()?)
    }

    /// The whole update, with every outside fact passed in.
    ///
    /// # Errors
    /// When the release cannot be fetched, verified, or installed.
    pub fn run_with_paths(
        io: &mut Io,
        opts: &Options,
        api_base: &str,
        current_version: &str,
        exe_path: &Path,
        machine: &Machine,
    ) -> Result<u8, Problem> {
        if !opts.check {
            Install::check_writable_install(exe_path)?;
        }
        let agent = Agent::agent();
        let url = Release::url(api_base, opts.tag.as_deref());
        let release = Download::fetch_release(&agent, &url, opts.tag.as_deref())?;
        let current = Release::normalize(current_version);
        let target = Release::normalize(release.tag_name());
        if opts.check {
            if Release::same_version(current_version, release.tag_name()) {
                SelfUpdate::say(io, &format!("losos {current} is up to date"))?;
            } else {
                SelfUpdate::say(
                    io,
                    &format!("losos {target} is available (running {current})"),
                )?;
            }
            return Ok(0);
        }
        if Release::same_version(current_version, release.tag_name()) && !opts.force {
            SelfUpdate::say(io, &format!("losos {current} is already up to date"))?;
            return Ok(0);
        }
        let bytes = Download::program(&agent, &release, machine)?;
        Install::atomic_replace(exe_path, &bytes)?;
        SelfUpdate::say(io, &format!("updated losos to {target}"))?;
        Ok(0)
    }

    fn say(io: &mut Io, text: &str) -> Result<(), Problem> {
        writeln!(io.out_mut(), "{text}").map_err(|error| {
            Problem::new(
                "losos::self_update::output",
                format!("could not write to standard output: {error}"),
            )
        })
    }
}

#[cfg(test)]
mod tests;
