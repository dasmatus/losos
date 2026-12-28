//! One changed path on its way out.

use std::fs::File;
use std::io::Read as _;
use std::time::SystemTime;

use losos_t3_core::{Content, FilePath, Frame, Gone, Kind, Limit, Piece, Put, Reading, Stamp};

use super::Sync;
use crate::files::known::Record;
use crate::files::spot::Spot;

/// A file that is being read and sent. When it changes meanwhile it is sent
/// again from its start, before anything that waits behind it.
pub(crate) struct Sending {
    path: FilePath,
    base: Option<Stamp>,
    old: Option<Content>,
    file: File,
    stamp: Stamp,
    size: u64,
    since: SystemTime,
    reading: Reading,
    at: u64,
    tries: u32,
}

impl Sync {
    /// Look at a path once more and begin to send it, if it is not what both
    /// ends know. `whole`: the other end asked for all of it.
    ///
    /// # Errors
    /// It cannot be read although it is there.
    pub(crate) fn send(
        &mut self,
        path: &FilePath,
        whole: bool,
    ) -> anyhow::Result<Option<(Frame, Option<Sending>)>> {
        let known = self.known.get(path).cloned();
        let base = known.as_ref().map(|record| record.stamp().clone());
        let Some(here) = self.here(path)? else {
            self.known.set(path, None);
            let gone = base.map(|base| Frame::Gone(Gone::new(path.clone(), Some(base))));
            return Ok(gone.map(|frame| (frame, None)));
        };
        // The other end may only ask for what is kept in step.
        if self.skips(path, here.is_folder()) {
            return Ok(None);
        }
        let hot = known.as_ref().is_some_and(Record::is_hot);
        if !whole && base.as_ref() == Some(&here) && !(hot && self.is_other(path, known.as_ref())) {
            self.known.set(path, known.map(Record::settled));
            return Ok(None);
        }
        if !matches!(here.kind(), Kind::File { .. }) {
            self.known.set(path, Some(Record::new(here.clone(), None)));
            let put = Put::new(path.clone(), base, here, true);
            return Ok(Some((Frame::Put(put), None)));
        }
        let old = known.and_then(|record| record.content().cloned());
        let old = old.filter(|_| !whole);
        let Some(sending) = Sending::open(self, path, base, old, 0)? else {
            // It went away or was swapped just now, which will be told.
            return Ok(None);
        };
        Ok(Some((sending.announce(), Some(sending))))
    }

    /// Whether a file with the stamp both ends know has another content.
    fn is_other(&self, path: &FilePath, known: Option<&Record>) -> bool {
        let known = known.and_then(Record::content);
        let spot = self.spot(path).ok().flatten();
        let Some((known, mut file)) = known.zip(spot.and_then(|spot| spot.read().ok())) else {
            return true;
        };
        let mut reading = Reading::default();
        while let Ok(block) = Sending::block(&mut file, u64::MAX) {
            if block.is_empty() {
                return reading.end() != *known;
            }
            reading.block(&block);
        }
        true
    }
}

impl Sending {
    fn open(
        sync: &Sync,
        path: &FilePath,
        base: Option<Stamp>,
        old: Option<Content>,
        tries: u32,
    ) -> anyhow::Result<Option<Self>> {
        let since = SystemTime::now();
        let Some(spot) = sync.spot(path)? else {
            return Ok(None);
        };
        let file = match spot.read() {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => {
                eprintln!("losos-t3: {} cannot be read", path.shown());
                return Ok(None);
            }
            Err(_) => return Ok(None),
        };
        let stat = rustix::fs::fstat(&file)?;
        let Some(stamp) = Spot::stamp_of(&stat) else {
            return Ok(None);
        };
        let Kind::File { size, .. } = *stamp.kind() else {
            return Ok(None);
        };
        Ok(Some(Self {
            path: path.clone(),
            base,
            old,
            file,
            stamp,
            size,
            since,
            reading: Reading::default(),
            at: 0,
            tries,
        }))
    }

    fn announce(&self) -> Frame {
        let whole = self.old.is_none();
        Frame::Put(Put::new(
            self.path.clone(),
            self.base.clone(),
            self.stamp.clone(),
            whole,
        ))
    }

    /// The next block, or what is left of `most` bytes.
    fn block(file: &mut File, most: u64) -> std::io::Result<Vec<u8>> {
        let most = most.min(Limit::Block.bytes() as u64);
        let mut block = Vec::new();
        file.take(most).read_to_end(&mut block)?;
        Ok(block)
    }

    /// The next frame, and what is left of the file after it.
    ///
    /// # Errors
    /// The disk fails.
    pub(crate) fn next(mut self, sync: &mut Sync) -> anyhow::Result<Option<(Frame, Option<Self>)>> {
        while self.at < self.size {
            let block = Self::block(&mut self.file, self.size - self.at)?;
            let whole = (self.size - self.at).min(Limit::Block.bytes() as u64);
            if block.len() as u64 != whole {
                // It was cut short while it was read.
                return self.again(sync);
            }
            let (at, index) = (self.at, self.reading.blocks());
            self.at += whole;
            let hash = self.reading.block(&block);
            if !self.old.as_ref().is_some_and(|old| old.has(index, &hash)) {
                let piece = Piece::Bytes { at, bytes: block };
                return Ok(Some((Frame::PutMore(piece), Some(self))));
            }
        }
        // A log that never rests is sent as it was when it was opened.
        if self.tries < 3 && sync.here(&self.path)?.as_ref() != Some(&self.stamp) {
            return self.again(sync);
        }
        let content = self.reading.end();
        let digest = content.digest();
        let record = Record::read_at(self.stamp, Some(content), self.since);
        sync.known.set(&self.path, Some(record));
        Ok(Some((Frame::PutMore(Piece::End(digest)), None)))
    }

    fn again(self, sync: &mut Sync) -> anyhow::Result<Option<(Frame, Option<Self>)>> {
        if self.tries > 100 {
            eprintln!("losos-t3: {} never rests", self.path.shown());
            return Ok(None);
        }
        let again = Self::open(sync, &self.path, self.base, self.old, self.tries + 1)?;
        match again {
            Some(again) => Ok(Some((again.announce(), Some(again)))),
            // Gone, or a folder by now.
            None => sync.send(&self.path, false),
        }
    }
}
