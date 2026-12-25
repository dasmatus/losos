//! The command line, as cargo hands it over.

use std::path::PathBuf;

use crate::args::Args;

fn parse(args: &[&str]) -> anyhow::Result<Args> {
    Args::parse(args.iter().map(|arg| (*arg).to_owned()))
}

#[test]
fn cargo_s_subcommand_name_is_skipped() {
    let args = parse(&["losos-rules", "src/main.rs"]).expect("parses");
    assert_eq!(*args.files(), [PathBuf::from("src/main.rs")]);
    assert!(!args.update());
}

#[test]
fn update_takes_no_files() {
    assert!(parse(&["losos-rules", "--update"])
        .expect("parses")
        .update());
    assert!(parse(&["--update", "src/main.rs"]).is_err());
    assert!(parse(&["--frobnicate"]).is_err());
}
