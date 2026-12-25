//! The person's files on the box, over `WebDAV` with this computer's own
//! app password.

mod changes;
mod look;

use std::fs::File;
use std::io::{self, Read, Write};

use base64::Engine;
use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};

use super::xml::{Listed, Multistatus};
use crate::computer::Credential;
use crate::envelope::unreachable;
use crate::http::files::{Answer, Dav};
use crate::http::{Http, Trust};
use crate::problem::{Problem, Result};
use crate::tr;

/// How the box answered a change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Told {
    /// Done; the new `ETag`, where the box sends one.
    Done(Option<String>),
    /// It changed on the box since it was listed.
    Changed,
    /// No, and why.
    Refused(String),
}

/// The box's side.
pub(super) struct Remote {
    http: Http,
    url: String,
    /// `/remote.php/dav/files/<login>`.
    files: String,
    proof: String,
}

impl Remote {
    pub(super) fn new(credential: &Credential, pin: Option<&str>) -> Remote {
        let proof = format!("{}:{}", credential.user(), credential.secret());
        let proof = base64::engine::general_purpose::STANDARD.encode(proof);
        Remote {
            http: Http::new(pin.map_or(Trust::Public, |pin| Trust::Pinned(pin.to_string()))),
            url: credential.url().trim_end_matches('/').to_string(),
            files: format!(
                "/remote.php/dav/files/{}",
                Remote::encoded(credential.user())
            ),
            proof: format!("Basic {proof}"),
        }
    }

    fn encoded(path: &str) -> String {
        let kept: &'static AsciiSet = const {
            &NON_ALPHANUMERIC
                .remove(b'/')
                .remove(b'-')
                .remove(b'_')
                .remove(b'.')
                .remove(b'~')
        };
        utf8_percent_encode(path, kept).to_string()
    }

    fn call(
        &self,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: Option<(u64, &mut dyn Read)>,
    ) -> Result<Answer> {
        let url = format!("{}{}/{}", self.url, self.files, Remote::encoded(path));
        let call = Dav::build()
            .method(method)
            .url(&url)
            .proof(&self.proof)
            .headers(headers)
            .done();
        let answer = self
            .http
            .dav(&call, body)
            .map_err(|error| unreachable(&self.url, error))?;
        match answer.status() {
            401 => Err(Problem::new(
                "losos::sync::password",
                tr!("tui.sync.password"),
            )),
            500.. if answer.status() != 507 => Err(Problem::new(
                "losos::sync::box",
                tr!("tui.sync.box", url = &self.url, status = answer.status()),
            )),
            _ => Ok(answer),
        }
    }

    /// A folder's own entry first, then what is in it.
    fn list(&self, path: &str, depth: &str) -> Result<Vec<Listed>> {
        let odd = || Problem::new("losos::sync::box", tr!("tui.computer.oddAnswer"));
        let question = Multistatus::question();
        let size = u64::try_from(question.len()).map_err(|_| odd())?;
        let headers = [("Depth", depth), ("Content-Type", "application/xml")];
        let answer = self.call(
            "PROPFIND",
            path,
            &headers,
            Some((size, &mut question.as_bytes())),
        )?;
        if answer.status() != 207 {
            return Err(odd());
        }
        let mut text = String::new();
        // A folder of a hundred thousand files, and no more than that.
        answer
            .into_body()
            .take(64 << 20)
            .read_to_string(&mut text)
            .map_err(|error| self.broken(&error))?;
        Multistatus::read(&text).map_err(|_| odd())
    }

    fn broken(&self, error: &io::Error) -> Problem {
        unreachable(
            &self.url,
            crate::http::HttpError::Unreachable(error.to_string()),
        )
    }

    /// Begin to read the file at `path`.
    pub(super) fn open(&self, path: &str) -> Result<Answer> {
        self.call("GET", path, &[], None)
    }

    /// Fetch `path` into `part`: its `ETag`, or `None` when it is gone.
    pub(super) fn download(&self, path: &str, part: &std::path::Path) -> Result<Told> {
        let mut answer = self.open(path)?;
        match answer.status() {
            200 => {}
            404 => return Ok(Told::Changed),
            status => return Ok(Told::Refused(status.to_string())),
        }
        let here = |error: &io::Error| Problem::new("losos::sync::folder", error.to_string());
        let mut file = File::create(part).map_err(|error| here(&error))?;
        let mut piece = vec![0; 1 << 16];
        loop {
            let read = answer
                .body_mut()
                .read(&mut piece)
                .map_err(|error| self.broken(&error))?;
            if read == 0 {
                break;
            }
            file.write_all(&piece[..read])
                .map_err(|error| here(&error))?;
        }
        file.sync_all().map_err(|error| here(&error))?;
        Ok(Told::Done(answer.into_etag()))
    }
}
