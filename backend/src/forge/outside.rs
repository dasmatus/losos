//! Reading other sites, for the pictures in descriptions and comments.
//! `losos-repos read-outside` does it, one process per question, with the
//! network and no files (`modules/repos-outside.nix`): the server itself, with
//! everyone's code in it, cannot. The question is one line, the answer a line
//! and the bytes ([`losos_forge_core::outside`]).

use losos_forge_core::outside::{Answer, Ask, Curl, Limit};
use std::io::{BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Where such questions go.
#[derive(Debug, Clone)]
pub enum Outside {
    /// To the fetcher on this socket.
    Socket(PathBuf),
    /// To this curl, run by the server itself: on a developer's machine,
    /// and in tests.
    Curl(String),
}

impl Default for Outside {
    fn default() -> Outside {
        Outside::Curl("curl".into())
    }
}

impl Outside {
    /// The fetcher on the socket `LOSOS_REPOS_OUTSIDE_SOCKET` names, which
    /// `modules/repos-outside.nix` sets; curl without it.
    #[must_use]
    pub fn from_env() -> Outside {
        std::env::var_os("LOSOS_REPOS_OUTSIDE_SOCKET")
            .map_or_else(Outside::default, |path| Outside::Socket(path.into()))
    }

    /// The fetcher's side: one question in, its answer out, then the end.
    /// # Errors
    /// When the other end goes away.
    pub fn serve_one(curl: &str, input: impl Read, mut output: impl Write) -> std::io::Result<()> {
        let mut line = String::new();
        let input = input.take(Ask::longest_line() as u64);
        std::io::BufReader::new(input).read_line(&mut line)?;
        let answer = Ask::read(&line).map_or_else(
            || Answer::failed("the question was not understood".into()),
            |ask| Self::curl(curl, &ask),
        );
        output.write_all(answer.head().as_bytes())?;
        output.write_all(b"\n")?;
        output.write_all(answer.body())?;
        output.flush()
    }

    fn curl(curl: &str, ask: &Ask) -> Answer {
        let ran = std::process::Command::new(curl)
            .args(Curl::arguments(ask))
            .stdin(std::process::Stdio::null())
            .output();
        match ran {
            Ok(out) => Curl::answer(
                out.status.code().unwrap_or(-1),
                &out.stdout,
                &String::from_utf8_lossy(&out.stderr),
            ),
            Err(error) => Answer::failed(format!("could not run curl: {error}")),
        }
    }

    /// The server's side: what the other site said.
    pub(super) fn ask(&self, ask: &Ask) -> Answer {
        match self {
            Outside::Curl(curl) => Self::curl(curl, ask),
            Outside::Socket(path) => Self::over(path, ask).unwrap_or_else(|error| {
                Answer::failed(format!("the fetcher did not answer: {error}"))
            }),
        }
    }

    fn over(path: &Path, ask: &Ask) -> std::io::Result<Answer> {
        let mut stream = std::os::unix::net::UnixStream::connect(path)?;
        let patience = Limit::Seconds.value() as u64 + 10;
        stream.set_read_timeout(Some(Duration::from_secs(patience)))?;
        stream.write_all(ask.line().as_bytes())?;
        let mut raw = Vec::new();
        stream
            .take(Answer::longest() as u64)
            .read_to_end(&mut raw)?;
        Answer::read(&raw).ok_or_else(|| std::io::ErrorKind::InvalidData.into())
    }
}

#[cfg(test)]
mod tests;
