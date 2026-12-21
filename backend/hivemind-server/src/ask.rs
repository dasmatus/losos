//! `losos-hivemind ask <word>...`: one line to the control socket and its
//! answer on stdout, for lososd's hive plugin, which reaches programs but
//! not sockets. It runs as root under lososd, the socket's only opener.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::process::ExitCode;

/// One question for the running service.
pub struct Ask {
    words: Vec<String>,
}

impl Ask {
    /// The words after `ask`, or `None` when the program was not asked.
    #[must_use]
    pub fn from_args(args: &[String]) -> Option<Self> {
        match args {
            [_, first, words @ ..] if first == "ask" => Some(Self {
                words: words.to_vec(),
            }),
            _ => None,
        }
    }

    /// The control line: the words joined by tabs. A word holding a tab or
    /// a line break would split into two, so it is refused.
    #[must_use]
    pub fn line(&self) -> Option<String> {
        let clean = |w: &String| !w.contains(['\t', '\n', '\r']);
        (!self.words.is_empty() && self.words.iter().all(clean))
            .then(|| format!("{}\n", self.words.join("\t")))
    }

    /// Send the line to `control`, print the answer, and exit 0 only on `ok`.
    #[must_use = "the exit code is the process exit code: 0 only when the peer answered ok"]
    pub fn run(&self, control: &str) -> ExitCode {
        let Some(line) = self.line() else {
            eprintln!("hivemind ask: a word is empty or holds a tab or line break");
            return ExitCode::from(2);
        };
        match Self::exchange(control, &line) {
            Ok(answer) => {
                print!("{answer}");
                if answer == "ok\n" || answer.starts_with("ok\t") {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                }
            }
            Err(e) => {
                eprintln!("hivemind ask: the service does not answer on {control}: {e}");
                ExitCode::from(3)
            }
        }
    }

    fn exchange(control: &str, line: &str) -> std::io::Result<String> {
        let mut stream = UnixStream::connect(control)?;
        stream.set_read_timeout(Some(std::time::Duration::from_secs(30)))?;
        stream.write_all(line.as_bytes())?;
        let mut answer = String::new();
        BufReader::new(stream).read_line(&mut answer)?;
        Ok(answer)
    }
}
