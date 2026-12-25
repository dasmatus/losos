//! What `losos sync` changes on the box.

use std::io::Read;

use super::{Remote, Told};
use crate::http::files::Answer;
use crate::problem::Result;
use crate::tr;

impl Remote {
    /// Send `size` bytes of `body` as `path`, over the version `etag` or, with
    /// none, only where nothing is.
    pub(in crate::sync) fn upload(
        &self,
        path: &str,
        (size, body): (u64, &mut dyn Read),
        modified: u64,
        etag: Option<&str>,
    ) -> Result<Told> {
        let modified = modified.to_string();
        let quoted = etag.map(|etag| format!("\"{etag}\""));
        let condition = match &quoted {
            Some(quoted) => ("If-Match", quoted.as_str()),
            None => ("If-None-Match", "*"),
        };
        let headers = [("X-OC-Mtime", modified.as_str()), condition];
        self.call("PUT", path, &headers, Some((size, body)))
            .map(Remote::told)
    }

    pub(in crate::sync) fn folder(&self, path: &str) -> Result<Told> {
        let answer = self.call("MKCOL", path, &[], None)?;
        // Already there is as good.
        Ok(match answer.status() {
            405 => Told::Done(None),
            _ => Remote::told(answer),
        })
    }

    pub(in crate::sync) fn delete(&self, path: &str, etag: &str) -> Result<Told> {
        let quoted = format!("\"{etag}\"");
        let answer = self.call("DELETE", path, &[("If-Match", &quoted)], None)?;
        Ok(match answer.status() {
            404 => Told::Done(None),
            _ => Remote::told(answer),
        })
    }

    /// Delete the folder `path` if nothing is left in it.
    pub(in crate::sync) fn delete_folder(&self, path: &str) -> Result<Told> {
        let listed = self.list(path, "1")?;
        match listed.as_slice() {
            [own] => self.delete(path, own.there().etag()),
            _ => Ok(Told::Changed),
        }
    }

    fn told(mut answer: Answer) -> Told {
        match answer.status() {
            200..=299 => Told::Done(answer.into_etag()),
            404 | 409 | 412 => Told::Changed,
            423 => Told::Refused(tr!("tui.sync.locked")),
            507 => Told::Refused(tr!("tui.sync.full")),
            status => {
                let mut said = String::new();
                let _ = answer
                    .body_mut()
                    .by_ref()
                    .take(4096)
                    .read_to_string(&mut said);
                tracing::debug!(status, said, "the box refused a change");
                Told::Refused(tr!("tui.sync.refused", status = status))
            }
        }
    }
}
