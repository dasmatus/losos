//! Changing the files of this side to what the other end sent.

use std::io;

use losos_t3_core::{FilePath, Kind, Put};

use super::Sync;
use crate::files::part::Part;
use crate::files::spot::Spot;

impl Sync {
    /// A new part, with the blocks that are not sent in it.
    pub(super) fn part(&self, put: &Put) -> io::Result<Part> {
        let size = match put.stamp().kind() {
            Kind::File { size, .. } => *size,
            Kind::Folder | Kind::Link { .. } => 0,
        };
        let mut part = self.stage.part(size)?;
        if !put.is_whole() {
            let old = self.spot(put.path())?.map(|spot| spot.read());
            // Without the old file the digest is wrong, and it comes again.
            if let Some(Ok(old)) = old {
                part.begin_as(old)?;
            }
        }
        Ok(part)
    }

    /// Make a folder or a symlink. Not when something else has to stay.
    pub(super) fn make(&self, put: &Put) -> io::Result<bool> {
        if !self.clear(put.path(), put.stamp().is_folder())? {
            return Ok(false);
        }
        let Some(spot) = self.new_spot(put.path())? else {
            return Ok(false);
        };
        match put.stamp().kind() {
            Kind::Folder => spot.make_folder(put.stamp().mode())?,
            Kind::Link { target } => spot.make_link(target)?,
            Kind::File { .. } => {}
        }
        Ok(true)
    }

    /// Put a whole file in its place. Not when something else has to stay.
    pub(super) fn finish(&self, put: &Put, part: Part) -> io::Result<bool> {
        if !self.clear(put.path(), false)? {
            return Ok(false);
        }
        let Some(spot) = self.new_spot(put.path())? else {
            return Ok(false);
        };
        self.stage.place(part, &spot, put.stamp())?;
        Ok(true)
    }

    fn new_spot(&self, path: &FilePath) -> io::Result<Option<Spot>> {
        let located = self.roots.locate(path).map_err(io::Error::other)?;
        self.place.make_spot(&located)
    }

    /// Make way for something of another kind. Not when there is something
    /// in a folder that the other end cannot know of.
    fn clear(&self, path: &FilePath, folder: bool) -> io::Result<bool> {
        match self.here(path)? {
            Some(here) if here.is_folder() && !folder => self.remove(path),
            Some(here) if !here.is_folder() && folder => self.remove(path),
            Some(here) if matches!(here.kind(), Kind::Link { .. }) => self.remove(path),
            Some(_) | None => Ok(true),
        }
    }

    pub(super) fn remove(&self, path: &FilePath) -> io::Result<bool> {
        let Some(spot) = self.spot(path)? else {
            return Ok(true);
        };
        if !spot.stamp()?.is_some_and(|stamp| stamp.is_folder()) {
            spot.remove()?;
            return Ok(true);
        }
        // What is left out of step goes with the folder it is in.
        for name in spot.list()? {
            let inside = path.child(&name).map_err(io::Error::other)?;
            let folder = self.here(&inside)?.is_some_and(|stamp| stamp.is_folder());
            if !self.skips(&inside, folder) {
                return Ok(false);
            }
        }
        spot.remove_folder()?;
        Ok(true)
    }
}
