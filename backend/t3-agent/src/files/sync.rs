//! The session's folders on this side.

mod arriving;
mod changes;
mod placing;
mod sending;

use std::collections::BTreeSet;
use std::io;
use std::time::SystemTime;

use anyhow::Context as _;
use losos_t3_core::{FilePath, Manifest, Root, Roots, Side, Sort, Stamp};

use super::known::{Known, Record};
use super::part::Stage;
use super::place::Place;
use super::spot::Spot;
use super::watch::Watch;
use crate::home::Home;
use arriving::Arriving;

pub(crate) use arriving::Todo;
pub(crate) use sending::Sending;

/// The folders, what both ends last had in them, and the watch over them.
pub(crate) struct Sync {
    side: Side,
    roots: Roots,
    place: Place,
    stage: Stage,
    watch: Watch,
    known: Known,
    /// Folders with a CACHEDIR.TAG: anyone may make them again.
    tagged: BTreeSet<FilePath>,
    arriving: Option<Arriving>,
    /// Files that were asked for once more.
    wanted: BTreeSet<FilePath>,
}

impl Sync {
    /// # Errors
    /// The home folder is not there or cannot be written to.
    pub(crate) fn open(side: Side, home: &Home) -> anyhow::Result<Self> {
        let place = Place::open(home.at()).context("opening the home folder")?;
        Ok(Self {
            side,
            stage: Stage::open(&place).context("making a folder for files on their way")?,
            place,
            roots: Roots::new(home.name().clone()),
            watch: Watch::new(home.clone()).context("watching for changes")?,
            known: Known::default(),
            tagged: BTreeSet::new(),
            arriving: None,
            wanted: BTreeSet::new(),
        })
    }

    /// Whether changes of `folder` are kept in step already.
    pub(crate) fn covers(&self, folder: &FilePath) -> bool {
        self.roots.covers(folder)
    }

    /// Keep one more folder in step, and say what is in it now.
    ///
    /// # Errors
    /// It is not below the home folder, or something else is in its place.
    pub(crate) fn add(&mut self, root: &Root) -> anyhow::Result<Manifest> {
        let number = self.roots.add(root.clone())?;
        let name = || format!("opening {}", root.path().shown());
        self.place.add(self.roots.home(), root).with_context(name)?;
        let now = SystemTime::now();
        let manifest = self.scan(number).with_context(name)?;
        self.known.add(&manifest, now);
        Ok(manifest)
    }

    /// Note that the other end has `theirs` at `path`.
    pub(crate) fn note(&mut self, path: &FilePath, theirs: Option<Stamp>) {
        let record = theirs.map(|stamp| Record::new(stamp, None));
        self.known.set(path, record);
    }

    /// Return when files changed and have had a moment to come to rest.
    pub(crate) async fn restless(&mut self) {
        self.watch.restless().await;
    }

    /// The place of a path on this machine.
    pub(super) fn spot(&self, path: &FilePath) -> io::Result<Option<Spot>> {
        let located = self.roots.locate(path).map_err(io::Error::other)?;
        self.place.spot(&located)
    }

    /// What is at a path now.
    pub(super) fn here(&self, path: &FilePath) -> io::Result<Option<Stamp>> {
        self.spot(path)?.map_or(Ok(None), |spot| spot.stamp())
    }

    /// Whether a path is not kept in step.
    pub(super) fn skips(&self, path: &FilePath, folder: bool) -> bool {
        self.roots.skips(path, folder)
            || self
                .tagged
                .iter()
                .any(|tagged| tagged == path || tagged.within(path).is_some())
    }

    /// Read one of the session's folders from its top.
    pub(super) fn scan(&mut self, number: usize) -> io::Result<Manifest> {
        let mut found = Manifest::default();
        let Some(root) = self.roots.get(number).cloned() else {
            return Ok(found);
        };
        if root.sort() == Sort::File {
            // The folder around it is watched, and the rest of it skipped.
            if let Some(folder) = root.path().parent() {
                self.watch.add(&folder);
            }
            if let Some(stamp) = self.here(root.path())? {
                found.insert(root.path().clone(), stamp);
            }
            return Ok(found);
        }
        self.watch.add(root.path());
        let names = self.place.list(number)?;
        self.walk(root.path().clone(), names, &mut found);
        Ok(found)
    }

    /// Watch a folder that came to be there, and find what is in it.
    pub(super) fn enter(&mut self, folder: &FilePath, found: &mut Manifest) {
        self.watch.add(folder);
        let spot = self.spot(folder).ok().flatten();
        // A folder that went away again is told by itself.
        if let Some(names) = spot.and_then(|spot| spot.list().ok()) {
            self.walk(folder.clone(), names, found);
        }
    }

    /// Note everything in `folder`, which holds `names`, and below it. Each
    /// folder is watched before it is read, so nothing falls in between.
    fn walk(&mut self, folder: FilePath, names: Vec<Vec<u8>>, found: &mut Manifest) {
        let mut folders = vec![(folder, names)];
        while let Some((folder, names)) = folders.pop() {
            if self.is_tagged(&folder, &names) {
                self.leave_out(&folder);
                continue;
            }
            if let Some(stamp) = self.here(&folder).ok().flatten() {
                if self.roots.locate(&folder).is_ok() {
                    found.insert(folder.clone(), stamp);
                }
            }
            for name in names {
                let Ok(path) = folder.child(&name) else {
                    continue;
                };
                let Some(stamp) = self.here(&path).ok().flatten() else {
                    continue;
                };
                if self.skips(&path, stamp.is_folder()) {
                    continue;
                }
                if !stamp.is_folder() {
                    found.insert(path, stamp);
                    continue;
                }
                self.watch.add(&path);
                let spot = self.spot(&path).ok().flatten();
                if let Some(names) = spot.and_then(|spot| spot.list().ok()) {
                    folders.push((path, names));
                }
            }
        }
    }

    fn is_tagged(&self, folder: &FilePath, names: &[Vec<u8>]) -> bool {
        names.iter().any(|name| name == b"CACHEDIR.TAG") && self.roots.locate(folder).is_ok()
    }

    /// No longer keep a folder in step.
    pub(super) fn leave_out(&mut self, folder: &FilePath) {
        self.watch.remove(folder);
        for path in self.known.below(folder) {
            self.known.set(&path, None);
        }
        self.known.set(folder, None);
        self.tagged.insert(folder.clone());
    }
}
