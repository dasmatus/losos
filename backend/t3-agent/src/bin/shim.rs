//! `codex`, `claude` and `opencode` on the edge.

use std::process::ExitCode;

use losos_t3_agent::Shim;

fn main() -> ExitCode {
    let words = std::env::args_os().map(std::ffi::OsString::into_string);
    match words.collect::<Result<Vec<_>, _>>() {
        Ok(words) => Shim::run(words),
        Err(word) => {
            eprintln!("losos-t3-shim: {} is not text", word.display());
            ExitCode::from(64)
        }
    }
}
