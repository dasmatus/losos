//! One changed path on its way in.

use anyhow::{bail, Context as _};
use losos_t3_core::{Broken, FilePath, Gone, Kind, Piece, Put, Stamp, Verdict};

use super::Sync;
use crate::files::known::Record;
use crate::files::part::Part;

/// What the other end has to be told about a change that came in.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Todo {
    /// Nothing.
    Nothing,
    /// This side's own version counts: send it.
    Send(FilePath),
    /// The file has to come once more and whole. What follows it waits.
    Again(FilePath),
}

/// A file whose pieces are coming in.
pub(crate) struct Arriving {
    put: Put,
    /// Nothing when this side keeps its own.
    part: Option<Part>,
}

impl Sync {
    /// What to do with a change to `path`, and nothing if it is left out.
    fn verdict(
        &self,
        path: &FilePath,
        base: Option<&Stamp>,
        new: Option<&Stamp>,
    ) -> anyhow::Result<Option<Verdict>> {
        // A path outside is a lie, not a mistake, and ends the session.
        self.roots.locate(path)?;
        let known = self.known.stamp(path);
        let folder = new.or(known).is_some_and(Stamp::is_folder);
        if self.roots.skips(path, folder) {
            return Ok(None);
        }
        let here = self.here(path)?;
        if self.wanted.contains(path) && here.as_ref() == known {
            return Ok(Some(Verdict::Take));
        }
        Ok(Some(self.side.settle(here.as_ref(), known, base, new)))
    }

    /// Ask for a file once more. The other end does not send it often enough
    /// to be asked ten thousand times.
    fn want(&mut self, path: FilePath) -> anyhow::Result<Todo> {
        self.wanted.insert(path.clone());
        if self.wanted.len() > 10_000 {
            return Err(Broken::TooMuch.into());
        }
        Ok(Todo::Again(path))
    }

    fn agree(&mut self, path: &FilePath, verdict: Verdict, new: Option<&Stamp>) -> Todo {
        let same = self.known.stamp(path) == new;
        match verdict {
            Verdict::Same | Verdict::Send if !same => self.note(path, new.cloned()),
            Verdict::Same | Verdict::Send | Verdict::Take | Verdict::Keep => {}
        }
        if verdict == Verdict::Send {
            Todo::Send(path.clone())
        } else {
            Todo::Nothing
        }
    }

    /// A path changed at the other end.
    ///
    /// # Errors
    /// The path is not the session's, or the disk does not take it.
    pub(crate) fn put(&mut self, put: Put) -> anyhow::Result<Todo> {
        self.arriving = None;
        let name = put.path().shown();
        let verdict = self.verdict(put.path(), put.base(), Some(put.stamp()))?;
        let file = matches!(put.stamp().kind(), Kind::File { .. });
        if file {
            let part = match verdict {
                Some(Verdict::Take) => Some(self.part(&put).with_context(|| name)?),
                _ => None,
            };
            self.arriving = Some(Arriving { put, part });
            return Ok(Todo::Nothing);
        }
        self.wanted.remove(put.path());
        let Some(verdict) = verdict else {
            return Ok(Todo::Nothing);
        };
        if verdict != Verdict::Take {
            return Ok(self.agree(put.path(), verdict, Some(put.stamp())));
        }
        if self.make(&put).with_context(|| name)? {
            let record = Record::new(put.stamp().clone(), None);
            self.known.set(put.path(), Some(record));
            return Ok(Todo::Nothing);
        }
        Ok(self.agree(put.path(), Verdict::Send, Some(put.stamp())))
    }

    /// Part of the file of the last put.
    ///
    /// # Errors
    /// There is no such file, it is damaged, or the disk does not take it.
    pub(crate) fn piece(&mut self, piece: Piece) -> anyhow::Result<Todo> {
        let digest = match piece {
            Piece::Bytes { at, bytes } => {
                if let Some(part) = self.arriving.as_ref().and_then(|file| file.part.as_ref()) {
                    if !part.write(at, &bytes)? {
                        bail!("the other end sent more of a file than there is");
                    }
                }
                return Ok(Todo::Nothing);
            }
            Piece::End(digest) => digest,
        };
        let Some(Arriving { put, part }) = self.arriving.take() else {
            bail!("the other end sent the end of no file");
        };
        let path = put.path().clone();
        // Whoever works here may have changed it since the first piece.
        let Some(verdict) = self.verdict(&path, put.base(), Some(put.stamp()))? else {
            return Ok(Todo::Nothing);
        };
        let (Verdict::Take, Some(mut part)) = (verdict, part) else {
            // What was not taken at first is not all here.
            return if verdict == Verdict::Take {
                self.want(path)
            } else {
                Ok(self.agree(&path, verdict, Some(put.stamp())))
            };
        };
        let content = part.content()?.filter(|content| content.digest() == digest);
        let Some(content) = content else {
            if put.is_whole() {
                bail!("{} was damaged on its way", path.shown());
            }
            return self.want(path);
        };
        self.wanted.remove(&path);
        let name = || format!("writing {}", path.shown());
        if self.finish(&put, part).with_context(name)? {
            let record = Record::new(put.stamp().clone(), Some(content));
            self.known.set(&path, Some(record));
            return Ok(Todo::Nothing);
        }
        Ok(self.agree(&path, Verdict::Send, Some(put.stamp())))
    }

    /// A path is gone at the other end.
    ///
    /// # Errors
    /// The path is not the session's, or it cannot be removed.
    pub(crate) fn gone(&mut self, gone: &Gone) -> anyhow::Result<Todo> {
        self.arriving = None;
        let path = gone.path();
        let verdict = self.verdict(path, gone.base(), None)?;
        self.wanted.remove(path);
        let Some(verdict) = verdict else {
            return Ok(Todo::Nothing);
        };
        if verdict != Verdict::Take {
            return Ok(self.agree(path, verdict, None));
        }
        let name = || format!("removing {}", path.shown());
        if self.remove(path).with_context(name)? {
            self.known.set(path, None);
            return Ok(Todo::Nothing);
        }
        // Something in it is new here and brings the folder back.
        Ok(self.agree(path, Verdict::Send, None))
    }
}
