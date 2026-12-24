//! `losos-db copy FROM TO`: a consistent copy of a file of tables, taken
//! while its service runs, for the backup. The service opens the file with
//! `Open::shared`; nothing beside the file is made or changed here.

use anyhow::{bail, Context, Result};
use losos_db::Open;
use std::path::PathBuf;
use std::time::Duration;

fn main() -> Result<()> {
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
    let source = Open::new()
        .shared()
        .read_only()
        .wait(Duration::from_secs(60))
        .at(&from)?;
    source
        .copy_to(&to)
        .with_context(|| format!("copying {}", from.display()))?;
    let copy = Open::new().read_only().at(&to)?;
    Ok(copy.check(&to)?)
}
