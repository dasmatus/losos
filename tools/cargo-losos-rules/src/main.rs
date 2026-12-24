//! `cargo losos-rules`: the code rules clippy cannot check, over every
//! member of the workspace (.claude/CLAUDE.md, Rules). With files named it
//! checks only those; `--update` lowers nix/cargo-rules.json after a fix, and
//! `--bare` builds the `no_std` crates for a target that has no std.

mod attrs;
mod bare;
mod baseline;
mod docs;
mod gate;
mod manifest;
mod names;
mod no_std;
mod report;
mod rule;
mod syntax;
mod test_code;
mod workspace;

#[cfg(test)]
mod tests;

fn main() -> anyhow::Result<()> {
    let args = gate::Args::parse(std::env::args().skip(1))?;
    gate::Gate::run(&args)
}
