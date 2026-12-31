//! Reading other sites, for the pictures in descriptions and comments and
//! for imports from GitHub. `losos-repos read-outside` does it, one process
//! per question, with the network and no files (`modules/repos-outside.nix`):
//! the server itself, with everyone's code in it, cannot. The question is one
//! line, the answer a line and the bytes ([`losos_forge_core::outside`]).

use code::Code;
use losos_forge_core::outside::{Answer, Ask, Curl, Limit};
use std::io::{BufRead, Read, Write};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

mod code;

/// Where such questions go.
#[derive(Debug, Clone)]
pub enum Outside {
    /// To the fetchers: pictures and GitHub's API on this socket, a whole
    /// repository on `code.sock` beside it.
    Socket(PathBuf),
    /// To these programs, run by the server itself: on a developer's
    /// machine, and in tests.
    Programs(Programs),
}

/// The programs that read other sites.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(new)]
pub struct Programs {
    curl: String,
    git: String,
}

impl Default for Outside {
    fn default() -> Outside {
        Outside::Programs(Programs::new("curl".into(), "git".into()))
    }
}

impl Programs {
    /// The fetcher's side: one question in, its answer out, then the end.
    /// # Errors
    /// When the other end goes away.
    pub fn serve_one(&self, input: impl Read, mut output: impl Write) -> std::io::Result<()> {
        let mut line = String::new();
        let input = input.take(Ask::longest_line() as u64);
        std::io::BufReader::new(input).read_line(&mut line)?;
        let answer = match Ask::read(&line) {
            None => Answer::failed("the question was not understood".into()),
            Some(Ask::Code { source, token }) => {
                return Code::new(&self.git, &source, token.as_deref()).send(output);
            }
            Some(ask) => self
                .fetch(&ask)
                .unwrap_or_else(|error| Answer::failed(format!("could not run curl: {error}"))),
        };
        output.write_all(answer.head().as_bytes())?;
        output.write_all(b"\n")?;
        output.write_all(answer.body())?;
        output.flush()
    }

    fn fetch(&self, ask: &Ask) -> std::io::Result<Answer> {
        let mut curl = std::process::Command::new(&self.curl)
            .args(Curl::arguments(ask))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        if let Some(mut stdin) = curl.stdin.take() {
            // A curl that ended already says why itself.
            let _ = stdin.write_all(Curl::settings(ask).as_bytes());
        }
        let out = curl.wait_with_output()?;
        Ok(Curl::answer(
            out.status.code().unwrap_or(-1),
            &out.stdout,
            &String::from_utf8_lossy(&out.stderr),
        ))
    }
}

impl Outside {
    /// The fetchers beside the socket `LOSOS_REPOS_OUTSIDE_SOCKET` names,
    /// which `modules/repos-outside.nix` sets; curl and git without it.
    #[must_use]
    pub fn from_env() -> Outside {
        std::env::var_os("LOSOS_REPOS_OUTSIDE_SOCKET")
            .map_or_else(Outside::default, |path| Outside::Socket(path.into()))
    }

    /// The server's side: what the other site said.
    pub(super) fn ask(&self, ask: &Ask) -> Answer {
        let said = || -> std::io::Result<Answer> {
            let patience = Limit::Seconds.value() as u64 + 10;
            let mut raw = Vec::new();
            self.put(ask, Duration::from_secs(patience))?
                .take(Answer::longest() as u64)
                .read_to_end(&mut raw)?;
            Answer::read(&raw).ok_or_else(|| std::io::ErrorKind::InvalidData.into())
        };
        said().unwrap_or_else(|error| Self::silent(&error))
    }

    /// Ask for a repository's code: the answer, and the bundle as something
    /// a program can read, when there is one.
    pub(super) fn code(&self, ask: &Ask) -> (Answer, Stdio) {
        let said = || -> std::io::Result<(Answer, UnixStream)> {
            let mut stream = self.put(ask, Duration::from_hours(3))?;
            let mut line = Vec::new();
            // One byte at a time: what follows is the bundle's.
            while line.last() != Some(&b'\n') && line.len() < 4096 {
                let mut byte = [0];
                stream.read_exact(&mut byte)?;
                line.push(byte[0]);
            }
            let answer = Answer::read(&line).ok_or(std::io::ErrorKind::InvalidData)?;
            Ok((answer, stream))
        };
        match said() {
            Ok((answer, stream)) => (answer, Stdio::from(OwnedFd::from(stream))),
            Err(error) => (Self::silent(&error), Stdio::null()),
        }
    }

    /// One unit of patience with a site that does not answer. A program on
    /// this machine, in a test or a trial, is not worth waiting for.
    pub(super) const fn patience(&self) -> Duration {
        match self {
            Outside::Socket(_) => Duration::from_secs(1),
            Outside::Programs(_) => Duration::from_millis(10),
        }
    }

    fn silent(error: &std::io::Error) -> Answer {
        Answer::failed(format!("the fetcher did not answer: {error}"))
    }

    /// The question on its way; the answer comes on the same stream.
    fn put(&self, ask: &Ask, patience: Duration) -> std::io::Result<UnixStream> {
        let mut stream = match self {
            Outside::Socket(path) if matches!(ask, Ask::Code { .. }) => {
                UnixStream::connect(path.with_file_name("code.sock"))?
            }
            Outside::Socket(path) => UnixStream::connect(path)?,
            Outside::Programs(programs) => {
                let (here, there) = UnixStream::pair()?;
                let programs = programs.clone();
                std::thread::spawn(move || programs.serve_one(&there, &there));
                here
            }
        };
        stream.set_read_timeout(Some(patience))?;
        stream.write_all(ask.line().as_bytes())?;
        Ok(stream)
    }
}

#[cfg(test)]
mod tests;
