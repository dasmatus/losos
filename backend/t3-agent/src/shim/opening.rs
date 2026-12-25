//! Folders that are being brought in step with the box, before the agent
//! hears of them.

use std::collections::BTreeMap;

use losos_t3_core::{Broken, FilePath, Frame, Have, Limit, Manifest, Root};

use crate::wire::Engine;

/// What this side has in one folder, and what the worker says it has.
struct Folder {
    mine: Manifest,
    theirs: Option<(bool, Manifest)>,
}

/// One round of opening folders, and the frames that wait for it.
#[derive(Default)]
pub(crate) struct Opening {
    number: u32,
    folders: BTreeMap<FilePath, Folder>,
    then: Vec<Frame>,
    /// How much the worker made this end remember in this round.
    weight: usize,
}

impl Opening {
    /// Open `roots` on both sides and hold `then` back until they are in
    /// step. Folders that are so already are left out, and those of nobody.
    ///
    /// # Errors
    /// A folder cannot be read.
    pub(crate) fn begin(
        &mut self,
        engine: &mut Engine,
        mut roots: Vec<Root>,
        then: Vec<Frame>,
    ) -> anyhow::Result<()> {
        // Always the same order: two sessions never wait for each other.
        roots.sort_by(|one, other| one.path().cmp(other.path()));
        for root in roots {
            if engine.sync().covers(root.path()) {
                continue;
            }
            let mine = engine.sync().add(&root)?;
            let path = root.path().clone();
            engine.send(Frame::Root(root, mine.digest()));
            let folder = Folder { mine, theirs: None };
            self.folders.insert(path, folder);
        }
        if self.folders.is_empty() {
            for frame in then {
                engine.send(frame);
            }
            return Ok(());
        }
        self.then.extend(then);
        // The lowest numbers are the engine's own.
        self.number = self.number.max(100) + 1;
        engine.send(Frame::Barrier(self.number));
        engine.pause(true);
        Ok(())
    }

    /// Whether nothing is being opened.
    pub(crate) fn is_done(&self) -> bool {
        self.folders.is_empty()
    }

    /// Note a part of what the worker has.
    ///
    /// # Errors
    /// It tells of more than a folder could hold.
    pub(crate) fn have(&mut self, have: Have) -> Result<(), Broken> {
        self.weight += have.weight();
        if self.weight > Limit::Asked.bytes() {
            return Err(Broken::TooMuch);
        }
        if let Some(folder) = self.folders.get_mut(have.root()) {
            let shared = have.is_shared();
            let theirs = folder.theirs.get_or_insert_default();
            theirs.0 = shared;
            theirs.1.extend(have.entries());
        }
        Ok(())
    }

    /// The worker has told everything: send what it lacks, and what waited.
    pub(crate) fn end(&mut self, engine: &mut Engine, number: u32) {
        // The second answer of a round says nothing new.
        if number != self.number || self.is_done() {
            return;
        }
        self.weight = 0;
        for (_, folder) in std::mem::take(&mut self.folders) {
            // Nothing told means nothing differs.
            let Some((shared, theirs)) = folder.theirs else {
                continue;
            };
            for (path, stamp) in folder.mine.compare(&theirs, shared).paths() {
                engine.sync().note(&path, stamp);
                engine.send_path(path);
            }
        }
        // The worker lets other sessions into these folders after this.
        engine.send(Frame::Barrier(self.number));
        for frame in self.then.drain(..) {
            engine.send(frame);
        }
        engine.pause(false);
    }
}
