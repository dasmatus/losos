//! What the tests' cloud holds: files in memory, with `ETag`s that change all
//! the way up.

use std::collections::BTreeMap;

/// Everything in the cloud.
#[derive(Default, losos_fields::Fields)]
#[fields(
    get(held, calls, password),
    set(id, password, breaks),
    edit(held),
    with(id, password)
)]
pub(super) struct Shelf {
    /// `None` is a folder.
    held: BTreeMap<String, (Option<Vec<u8>>, u64)>,
    tick: u64,
    /// Calls so far, as `METHOD path`.
    calls: Vec<String>,
    id: String,
    password: String,
    /// The path the cloud breaks at.
    breaks: Option<String>,
}

impl Shelf {
    /// Put `body` at `path`, or a folder, or with `Err` nothing at all.
    pub(super) fn put(&mut self, path: &str, body: Result<Option<&[u8]>, ()>) {
        self.tick += 1;
        match body {
            Ok(body) => {
                self.held
                    .insert(path.to_string(), (body.map(<[u8]>::to_vec), self.tick));
            }
            Err(()) => self
                .held
                .retain(|held, _| held != path && !held.starts_with(&format!("{path}/"))),
        }
        let mut above = path;
        while let Some((parent, _)) = above.rsplit_once('/') {
            if let Some(folder) = self.held.get_mut(parent) {
                folder.1 = self.tick;
            }
            above = parent;
        }
    }

    pub(super) fn text(&self, path: &str) -> Option<String> {
        let body = self.held.get(path)?.0.as_ref()?;
        Some(String::from_utf8_lossy(body).into_owned())
    }

    fn entry(&self, path: &str) -> String {
        let (body, etag) = match self.held.get(path) {
            Some((body, etag)) => (body.as_ref(), *etag),
            None => (None, self.tick),
        };
        let kind = body.map_or_else(
            || "<d:resourcetype><d:collection/></d:resourcetype>".to_string(),
            |body| format!("<d:getcontentlength>{}</d:getcontentlength>", body.len()),
        );
        let href = path.replace(' ', "%20");
        format!(
            "<d:response><d:href>/remote.php/dav/files/eva/{href}</d:href><d:propstat><d:prop>{kind}\
             <d:getetag>\"{etag}\"</d:getetag><oc:id>1{}</oc:id>\
             <d:getlastmodified>Tue, 22 Dec 2026 16:00:00 GMT</d:getlastmodified>\
             </d:prop></d:propstat></d:response>",
            self.id
        )
    }

    fn list(&self, folder: &str) -> Vec<u8> {
        let under = |path: &&String| match path.rsplit_once('/') {
            Some((parent, _)) => parent == folder,
            None => folder.is_empty(),
        };
        let inside: String = self
            .held
            .keys()
            .filter(under)
            .map(|path| self.entry(path))
            .collect();
        format!(
            "<d:multistatus xmlns:d=\"DAV:\" xmlns:oc=\"http://owncloud.org/ns\">{}{inside}\
             </d:multistatus>",
            self.entry(folder)
        )
        .into_bytes()
    }

    /// The answer: status, `ETag`, body.
    pub(super) fn answer(
        &mut self,
        method: &str,
        path: &str,
        asked: &Asked,
    ) -> (u16, u64, Vec<u8>) {
        self.calls.push(format!("{method} {path}"));
        let held = self.held.get(path).cloned();
        let etag = held.as_ref().map(|(_, etag)| *etag);
        let stale = asked.matches.is_some() && asked.matches != etag;
        match (method, held) {
            _ if self.breaks.as_deref() == Some(path) => (503, 0, Vec::new()),
            _ if !asked.proven => (401, 0, Vec::new()),
            ("PROPFIND", _) => (207, 0, self.list(path)),
            ("GET", Some((Some(body), etag))) => (200, etag, body),
            ("MKCOL", Some(_)) => (405, 0, Vec::new()),
            ("PUT" | "DELETE", _) if stale => (412, 0, Vec::new()),
            ("PUT", Some(_)) if asked.fresh => (412, 0, Vec::new()),
            ("PUT" | "MKCOL", _) => {
                let body = (method == "PUT").then_some(&*asked.body);
                self.put(path, Ok(body));
                (201, self.tick, Vec::new())
            }
            ("DELETE", Some(_)) => {
                self.put(path, Err(()));
                (204, 0, Vec::new())
            }
            _ => (404, 0, Vec::new()),
        }
    }
}

/// What a request says beside its first line.
#[derive(Default, losos_fields::Fields)]
#[fields(set(matches, fresh, proven), edit(body))]
pub(super) struct Asked {
    matches: Option<u64>,
    fresh: bool,
    proven: bool,
    body: Vec<u8>,
}
