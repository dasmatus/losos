//! `losos-db copy FROM TO`: a consistent copy of a file of tables, taken
//! while its service runs, for the backup. The service opens the file with
//! `Open::shared`; nothing in the file is changed here. It ends with 3 when
//! the copy is whole but the engine cannot read it, as with a damaged file.

use anyhow::{bail, Context, Result};
use losos_db::{Copied, Open};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

fn main() -> Result<ExitCode> {
    let words: Vec<_> = std::env::args_os().skip(1).collect();
    let [verb, from, to] = words.as_slice() else {
        bail!("usage: losos-db copy FROM TO");
    };
    if verb != "copy" {
        bail!("usage: losos-db copy FROM TO");
    }
    let (from, to) = (PathBuf::from(from), PathBuf::from(to));
    if !from.exists() {
        bail!("{} is not there", from.display());
    }
    let copied = Open::new()
        .wait(Duration::from_secs(60))
        .copy(&from, &to)
        .with_context(|| format!("copying {}", from.display()))?;
    if let Copied::Unread(why) = copied {
        eprintln!("losos-db: copied as it is, unread: {why}");
        return Ok(ExitCode::from(3));
    }
    Ok(ExitCode::SUCCESS)
}
