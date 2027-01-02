//! Programs that stand in for the real ones in tests.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

pub(crate) struct StandIn;

impl StandIn {
    /// Makes `script` a program at `file`. A shell writes it, because a test
    /// that starts a program while this one holds the file open for writing
    /// would make it unrunnable ("Text file busy").
    pub(crate) fn write(file: &Path, script: &str) {
        let mut shell = Command::new("sh")
            .args(["-c", "cat > \"$1\" && chmod 755 \"$1\"", "sh"])
            .arg(file)
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        let mut input = shell.stdin.take().unwrap();
        input.write_all(script.as_bytes()).unwrap();
        drop(input);
        assert!(shell.wait().unwrap().success());
    }
}
