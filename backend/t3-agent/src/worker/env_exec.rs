//! Running one command for the edge.

use std::os::unix::process::ExitStatusExt as _;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use losos_t3_core::{EnvAnswer, EnvLimit, FilePath};
use rustix::process::Pid;
use tokio::io::{AsyncRead, AsyncReadExt as _};
use tokio::process::Command;
use tokio::time::timeout;

use super::env::EnvRunner;
use super::leftovers::Leftovers;
use crate::home::Home;

impl EnvRunner {
    pub(super) async fn exec(
        command: &str,
        args: Option<&[String]>,
        cwd: Option<&str>,
        timeout_secs: u32,
        home: &Home,
    ) -> EnvAnswer {
        let folder = match Self::folder(home, cwd).await {
            Ok(folder) => folder,
            Err(answer) => return answer,
        };
        let mut build = if let Some(items) = args {
            let mut build = Command::new(command);
            build.args(items);
            build
        } else {
            let mut build = Command::new("/bin/bash");
            build.arg("-lc").arg(command);
            build
        };
        build
            .env_remove("LOSOS_T3_HOME")
            .env_remove("LOSOS_T3_HOME_AT")
            .env_remove("LOSOS_T3_LOOPBACK")
            .env("HOME", home.at())
            .env("PWD", &folder)
            .current_dir(&folder)
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = match build.spawn() {
            Ok(child) => child,
            Err(error) => return Self::failed(format!("{command} does not start: {error}")),
        };
        let Some(pid) = child
            .id()
            .and_then(|id| Pid::from_raw(i32::try_from(id).ok()?))
        else {
            return Self::failed(format!("{command} ended at once"));
        };
        let out = tokio::spawn(Self::drain(child.stdout.take()));
        let err = tokio::spawn(Self::drain(child.stderr.take()));
        let waited = timeout(Duration::from_secs(u64::from(timeout_secs)), child.wait()).await;
        let (timed_out, status) = match waited {
            Ok(Ok(status)) => (false, Some(status)),
            Ok(Err(error)) => return Self::failed(format!("waiting for {command}: {error}")),
            Err(_) => {
                let leftovers = Leftovers::of(pid);
                let ending = leftovers.end();
                let reaping = child.wait();
                let _ = tokio::join!(ending, reaping);
                (true, None)
            }
        };
        let (stdout, out_truncated) = out.await.unwrap_or_default();
        let (stderr, err_truncated) = err.await.unwrap_or_default();
        let (exit_code, signal) =
            status.map_or((None, None), |status| (status.code(), status.signal()));
        EnvAnswer::Exec {
            exit_code,
            signal,
            stdout,
            stderr,
            timed_out,
            truncated: out_truncated || err_truncated,
        }
    }

    async fn folder(home: &Home, cwd: Option<&str>) -> Result<PathBuf, EnvAnswer> {
        let Some(cwd) = cwd else {
            return Ok(home.at().to_path_buf());
        };
        let path = match FilePath::new(cwd.as_bytes()) {
            Ok(path) => path,
            Err(error) => return Err(Self::failed(error.to_string())),
        };
        let folder = home.place(&path);
        match tokio::fs::metadata(&folder).await {
            Ok(metadata) if metadata.is_dir() => Ok(folder),
            Ok(_) => Err(Self::failed(format!(
                "{} is not a directory",
                folder.display()
            ))),
            Err(error) => Err(Self::failed(format!("{}: {error}", folder.display()))),
        }
    }

    async fn drain(stream: Option<impl AsyncRead + Unpin + Send + 'static>) -> (String, bool) {
        let Some(mut stream) = stream else {
            return (String::new(), false);
        };
        let cap = EnvLimit::Output.value();
        let mut kept = Vec::new();
        let mut truncated = false;
        let mut buffer = [0_u8; 8192];
        loop {
            let read = match stream.read(&mut buffer).await {
                Ok(0) | Err(_) => break,
                Ok(read) => read,
            };
            let room = cap.saturating_sub(kept.len());
            if read > room {
                truncated = true;
                kept.extend_from_slice(&buffer[..room]);
            } else {
                kept.extend_from_slice(&buffer[..read]);
            }
        }
        (String::from_utf8_lossy(&kept).into_owned(), truncated)
    }
}
