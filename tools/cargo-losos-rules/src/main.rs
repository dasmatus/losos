//! `cargo losos-rules`: the code rules clippy cannot check, over every
//! member of the workspace (.claude/CLAUDE.md, Rules). With files named it
//! checks only those; `--update` lowers nix/cargo-rules.json after a fix.

mod attrs;
mod baseline;
mod docs;
mod gate;
mod manifest;
mod names;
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
