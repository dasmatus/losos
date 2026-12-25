//! The command line.

use std::path::PathBuf;

use anyhow::{bail, Result};

/// What the command line asked for.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Args {
    pub(crate) update: bool,
    pub(crate) init: bool,
    pub(crate) bare: bool,
    pub(crate) files: Vec<PathBuf>,
}

impl Args {
    /// Reads the arguments after the program; cargo passes `losos-rules`
    /// first when it runs this as `cargo losos-rules`.
    pub(crate) fn parse(args: impl IntoIterator<Item = String>) -> Result<Args> {
        let mut parsed = Args::default();
        for (index, arg) in args.into_iter().enumerate() {
            match arg.as_str() {
                "losos-rules" if index == 0 => {}
                "--update" => parsed.update = true,
                "--init" => parsed.init = true,
                "--bare" => parsed.bare = true,
                flag if flag.starts_with("--") => bail!(
                    "unknown flag {flag}\nusage: cargo losos-rules [--update | --init | --bare] [FILE...]"
                ),
                file => parsed.files.push(PathBuf::from(file)),
            }
        }
        if (parsed.update || parsed.init || parsed.bare) && !parsed.files.is_empty() {
            bail!("--update, --init and --bare read the whole workspace; give them no files");
        }
        Ok(parsed)
    }
}
