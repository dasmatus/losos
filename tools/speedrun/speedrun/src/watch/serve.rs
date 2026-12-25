//! `speedrun watch`: start the event thread, then answer each command on
//! the socket. A cookie file written and seen back orders the answer
//! after every event the command's own writes caused.

use super::changes::Changes;
use super::inotify_loop::Watcher;
use super::{AskLimit, Token, WatchFile};
use crate::error::{Fail, Result};
use crate::repo::Repo;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::{Arc, Condvar, Mutex, PoisonError};

/// What one connection asked for.
enum Request {
    Since,
    Stop,
}

impl Repo {
    /// Run the watcher for this worktree, or start one in the background,
    /// or stop the one that runs.
    pub(crate) fn watch(&self, background: bool, stop: bool) -> Result<()> {
        let meta = self.meta_dir(self.workspace());
        let socket = WatchFile::Socket.under(&meta);
        let running = UnixStream::connect(&socket).ok();
        if stop {
            if let Some(mut s) = running {
                s.write_all(b"stop\n")?;
                out!("stopped the watcher of '{}'", self.workspace());
            } else {
                out!("no watcher runs for '{}'", self.workspace());
            }
            return Ok(());
        }
        if running.is_some() {
            return Err(Fail::new("speedrun::watch", "a watcher already runs here"));
        }
        if background {
            let child = Command::new(std::env::current_exe()?)
                .arg("watch")
                .current_dir(self.root())
                .process_group(0)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()?;
            // Return once it answers, so the next command already asks it.
            let deadline = std::time::Instant::now()
                + std::time::Duration::from_millis(AskLimit::Millis as u64);
            while UnixStream::connect(&socket).is_err() && std::time::Instant::now() < deadline {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            out!(
                "watching {} in the background (pid {})",
                self.root().display(),
                child.id()
            );
            return Ok(());
        }
        let cookies = WatchFile::Cookies.under(&meta);
        let _ = fs::remove_dir_all(&cookies);
        fs::create_dir_all(&cookies)?;
        let inotify = inotify::Inotify::init()?;
        let _ = fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket)?;
        let watcher = Arc::new(
            Watcher::build()
                .root(self.root().clone())
                .cookies(cookies)
                .record(Mutex::new(Changes::new()))
                .seen(Condvar::new())
                .done(),
        );
        let events = Arc::clone(&watcher);
        std::thread::spawn(move || events.run_events(inotify));
        out!("watching {}", self.root().display());
        for stream in listener.incoming().flatten() {
            if matches!(watcher.serve_one(&stream), Some(Request::Stop)) {
                break;
            }
        }
        let _ = fs::remove_file(&socket);
        let _ = fs::remove_dir_all(watcher.cookies());
        Ok(())
    }
}

impl Watcher {
    /// Answer one connection; `None` when it could not be answered.
    fn serve_one(&self, stream: &UnixStream) -> Option<Request> {
        let limit = std::time::Duration::from_millis(AskLimit::Millis as u64);
        stream.set_read_timeout(Some(limit)).ok()?;
        let mut line = String::new();
        BufReader::new(stream).read_line(&mut line).ok()?;
        let since = match line.trim().split_once(' ') {
            Some(("since", t)) => Token::parse(t),
            _ if line.trim() == "stop" => return Some(Request::Stop),
            _ => return None,
        };
        let answer = self.answer_after_cookie(since)?;
        let mut writer = stream;
        writer.write_all(&answer).ok()?;
        Some(Request::Since)
    }

    /// The record's answer once the event thread has seen a fresh cookie.
    fn answer_after_cookie(&self, since: Option<Token>) -> Option<Vec<u8>> {
        let mut record = self.record().lock().unwrap_or_else(PoisonError::into_inner);
        *record.cookie_count_mut() += 1;
        let name = format!("{}", record.cookie_count());
        let path = self.cookies().join(&name);
        fs::write(&path, b"").ok()?;
        let limit = std::time::Duration::from_millis(AskLimit::Millis as u64);
        let deadline = std::time::Instant::now() + limit;
        while !record.cookies().contains(&name) {
            let left = deadline.checked_duration_since(std::time::Instant::now())?;
            record = self
                .seen()
                .wait_timeout(record, left)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        record.cookies_mut().remove(&name);
        let _ = fs::remove_file(&path);
        Some(record.answer(since).to_bytes())
    }
}
