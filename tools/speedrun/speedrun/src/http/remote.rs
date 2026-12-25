//! A speedrun server reached with curl, so TLS, proxies and
//! certificates are curl's.

use std::fs;
use std::io::{BufReader, Write};
use std::path::Path;
use std::process::{Command, Output, Stdio};

use speedrun_core::hash::ObjectId;

use crate::error::{Area, Result};
use crate::repo::FsStore;

use super::credential::{Credential, SignIn};
use super::heads::Heads;
use super::pack::{Carried, Pack};
use super::scratch::Scratch;

#[derive(losos_fields::Fields)]
#[fields(get(url))]
pub(super) struct Remote {
    url: String,
    /// Set from `SPEEDRUN_TOKEN`, or once the server asked for one.
    sign_in: Option<SignIn>,
}

/// The HTTP methods the calls use.
#[derive(Clone, Copy)]
pub(super) enum Method {
    Get,
    Post,
}

impl Remote {
    pub(super) fn new(url: &str) -> Remote {
        let token = std::env::var("SPEEDRUN_TOKEN")
            .ok()
            .filter(|t| !t.is_empty());
        Remote {
            url: url.trim_end_matches('/').to_string(),
            sign_in: token.map(|t| ("speedrun".to_string(), t)),
        }
    }

    /// One curl run; credentials go on stdin, never the command line.
    fn curl(&self, method: Method, url: &str, body: Option<&Path>, out: &Path) -> Result<Output> {
        let mut cmd = Command::new("curl");
        let method = match method {
            Method::Get => "GET",
            Method::Post => "POST",
        };
        cmd.args(["-sS", "--globoff", "-X", method, "-o"]).arg(out);
        cmd.args(["-w", "%{http_code}", "--config", "-"]);
        if let Some(b) = body {
            cmd.arg("--data-binary").arg(format!("@{}", b.display()));
            cmd.args(["-H", "Content-Type: application/x-speedrun"]);
        }
        cmd.arg(url)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = cmd.spawn().map_err(|e| {
            Area::Http
                .fail(format!("could not run curl: {e}"))
                .help("curl must be on PATH")
        })?;
        let mut stdin = child.stdin.take().expect("piped stdin");
        if let Some((user, pass)) = &self.sign_in {
            let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
            writeln!(stdin, "user = \"{}:{}\"", esc(user), esc(pass))?;
        }
        drop(stdin);
        Ok(child.wait_with_output()?)
    }

    /// One request, its answer into `out`. A 401 asks git credential
    /// once and tries again.
    pub(super) fn call(
        &mut self,
        method: Method,
        path: &str,
        body: Option<&Path>,
        out: &Path,
    ) -> Result<()> {
        let url = format!("{}/speedrun/{path}", self.url);
        for attempt in 0..2 {
            let done = self.curl(method, &url, body, out)?;
            let code: u16 = String::from_utf8_lossy(&done.stdout)
                .trim()
                .parse()
                .unwrap_or(0);
            if !done.status.success() || code == 0 {
                let why = String::from_utf8_lossy(&done.stderr).trim().to_string();
                return Err(Area::Http
                    .fail(format!("{url} could not be reached"))
                    .help(why));
            }
            if (200..300).contains(&code) {
                if attempt == 1 {
                    Credential::Approve.run(&self.url, self.sign_in.as_ref());
                }
                return Ok(());
            }
            if code != 401 || attempt == 1 {
                let text = fs::read_to_string(out).unwrap_or_default();
                let text: String = text.trim().chars().take(400).collect();
                return Err(Area::Http.fail(format!("{url} answered {code}")).help(text));
            }
            if let Some(old) = &self.sign_in {
                Credential::Reject.run(&self.url, Some(old));
            }
            self.sign_in = Credential::Fill.run(&self.url, None);
            if self.sign_in.is_none() {
                break;
            }
        }
        Err(Area::Http
            .fail(format!("{} wants a sign-in", self.url))
            .help(
                "set SPEEDRUN_TOKEN, put user:token in the URL, or set up a git credential helper",
            ))
    }

    pub(super) fn heads(&mut self) -> Result<Heads> {
        let out = Scratch::new("refs");
        self.call(Method::Get, "refs", None, out.path())?;
        Heads::parse(&out.text())
    }

    /// Fetch what `wants` reach and `haves` do not into `store`.
    pub(super) fn fetch(
        &mut self,
        store: &mut FsStore,
        wants: &[ObjectId],
        haves: &[ObjectId],
    ) -> Result<Carried> {
        let body = Scratch::new("want");
        let lines = wants.iter().map(|w| format!("want {}\n", w.to_hex()));
        let lines = lines.chain(haves.iter().map(|h| format!("have {}\n", h.to_hex())));
        fs::write(body.path(), lines.collect::<String>())?;
        let out = Scratch::new("pack");
        self.call(Method::Post, "upload", Some(body.path()), out.path())?;
        let mut file = BufReader::with_capacity(1 << 16, fs::File::open(out.path())?);
        Pack::read(store, &mut file)
    }
}
