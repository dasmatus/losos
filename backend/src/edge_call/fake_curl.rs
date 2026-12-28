//! A curl for the tests: it keeps what it was told and answers as the edge
//! of the test does.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The program, in a folder with what it was told and what it answers.
pub(crate) struct FakeCurl {
    dir: assert_fs::TempDir,
}

/// Which address was called: `/graphql`, or anything else.
#[derive(Clone, Copy)]
pub(crate) enum Called {
    Graph,
    Route,
}

impl Called {
    fn name(self) -> &'static str {
        match self {
            Called::Graph => "graph",
            Called::Route => "route",
        }
    }
}

impl FakeCurl {
    /// An edge that answers nothing: curl times out until told otherwise.
    pub(crate) fn new() -> FakeCurl {
        let dir = assert_fs::TempDir::new().unwrap();
        let made = FakeCurl { dir };
        made.program("curl", FakeCurl::script());
        made
    }

    /// Another program beside this one, which takes a second and then makes
    /// the file `done`.
    pub(crate) fn slow(&self, done: &Path) -> PathBuf {
        let script = format!("#!/bin/sh\nsleep 1\n: > '{}'\n", done.display());
        self.program("slow", &script)
    }

    /// A shell writes the script, because a test that starts a program while
    /// this one holds the file open would make it unrunnable.
    fn program(&self, name: &str, script: &str) -> PathBuf {
        let file = self.dir.path().join(name);
        let mut shell = Command::new("sh")
            .args(["-c", "cat > \"$1\" && chmod +x \"$1\"", "sh"])
            .arg(&file)
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        let mut input = shell.stdin.take().unwrap();
        input.write_all(script.as_bytes()).unwrap();
        drop(input);
        assert!(shell.wait().unwrap().success());
        file
    }

    /// The address is curl's last argument. With no answer kept for it, it
    /// fails as curl does on a timeout.
    fn script() -> &'static str {
        r#"#!/bin/sh
for url in "$@"; do :; done
case "$url" in */graphql) to=graph ;; *) to=route ;; esac
to="${0%/*}/$to"
echo call >> "$to.calls"
printf '%s\n' "$@" > "$to.args"
cat > "$to.body"
if [ -f "$to.answer" ]; then exec cat "$to.answer"; fi
echo "Operation timed out" >&2
exit 28
"#
    }

    #[must_use]
    pub(crate) fn answers(self, called: Called, status: u16, body: &str) -> FakeCurl {
        let answer = format!("{body}\n{status}");
        std::fs::write(self.file(called, "answer"), answer).unwrap();
        self
    }

    pub(crate) fn path(&self) -> PathBuf {
        self.dir.path().join("curl")
    }

    /// A file beside the program, for a token.
    pub(crate) fn holding(&self, name: &str, text: &str) -> PathBuf {
        let file = self.dir.path().join(name);
        std::fs::write(&file, text).unwrap();
        file
    }

    pub(crate) fn times(&self, called: Called) -> usize {
        std::fs::read_to_string(self.file(called, "calls")).map_or(0, |calls| calls.lines().count())
    }

    /// The last call's arguments, one a line.
    pub(crate) fn told(&self, called: Called) -> String {
        std::fs::read_to_string(self.file(called, "args")).unwrap()
    }

    /// The last call's stdin.
    pub(crate) fn given(&self, called: Called) -> serde_json::Value {
        serde_json::from_slice(&std::fs::read(self.file(called, "body")).unwrap()).unwrap()
    }

    fn file(&self, called: Called, what: &str) -> PathBuf {
        let dir: &Path = self.dir.path();
        dir.join(format!("{}.{what}", called.name()))
    }
}
