//! The edge and the worker in two temporary folders, without a connection.

use std::fs;
use std::path::{Path, PathBuf};

use losos_t3_core::{FilePath, Frame, Head, Root, Side, Sort};

use crate::files::{Sync, Todo};
use crate::home::Home;

#[derive(losos_fields::Fields)]
#[fields(get(edge, worker), edit(edge, worker))]
pub(super) struct Pair {
    folder: PathBuf,
    edge: Sync,
    worker: Sync,
}

impl Pair {
    /// Two homes with an empty project `work` in each.
    pub(super) fn new() -> Self {
        Self::with(|_, _| {})
    }

    /// The same, with something in the projects from before.
    pub(super) fn with(before: impl Fn(&Path, &Path)) -> Self {
        // One at a time in each test, and each test has its own thread.
        let thread = format!("{:?}", std::thread::current().id());
        let number: String = thread.chars().filter(char::is_ascii_digit).collect();
        let name = format!("losos-t3-files-{}-{number}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        let (edge, worker) = (folder.join("edge"), folder.join("worker"));
        fs::create_dir_all(edge.join("work")).unwrap();
        fs::create_dir_all(worker.join("work")).unwrap();
        before(&edge.join("work"), &worker.join("work"));
        let side = |side, at| {
            let name = FilePath::new("/home/coder").unwrap();
            Sync::open(side, &Home::new(name).lying_at(at)).unwrap()
        };
        let mut pair = Self {
            edge: side(Side::Edge, edge),
            worker: side(Side::Worker, worker),
            folder,
        };
        pair.open("work", Sort::Project);
        pair
    }

    /// Open one more folder on both sides, as the shim and the worker do.
    pub(super) fn open(&mut self, name: &str, sort: Sort) {
        let root = Root::new(Self::path(name), sort);
        let mine = self.edge.add(&root).unwrap();
        let theirs = self.worker.add(&root).unwrap();
        for (path, stamp) in mine.compare(&theirs, false).paths() {
            self.edge.note(&path, stamp);
            Self::send(&mut self.edge, &mut self.worker, &path, false);
        }
    }

    pub(super) fn path(name: &str) -> FilePath {
        FilePath::new(format!("/home/coder/{name}")).unwrap()
    }

    pub(super) fn on_edge(&self, name: &str) -> PathBuf {
        self.folder.join("edge/work").join(name)
    }

    pub(super) fn on_worker(&self, name: &str) -> PathBuf {
        self.folder.join("worker/work").join(name)
    }

    /// Carry what changed in the machine to the edge. Says how many frames
    /// that took.
    pub(super) fn edge_catches_up(&mut self) -> usize {
        Self::carry(&mut self.worker, &mut self.edge)
    }

    pub(super) fn worker_catches_up(&mut self) -> usize {
        Self::carry(&mut self.edge, &mut self.worker)
    }

    fn carry(from: &mut Sync, to: &mut Sync) -> usize {
        let changes = from.changes().unwrap();
        changes
            .iter()
            .map(|path| Self::send(from, to, path, false))
            .sum()
    }

    /// The worker sends one path to the edge.
    pub(super) fn worker_sends(&mut self, path: &FilePath) {
        Self::send(&mut self.worker, &mut self.edge, path, false);
    }

    /// Send one path as it is, with every frame through its bytes.
    pub(super) fn send(from: &mut Sync, to: &mut Sync, path: &FilePath, whole: bool) -> usize {
        let mut frames = 0;
        let mut next = from.send(path, whole).unwrap();
        while let Some((frame, rest)) = next {
            frames += 1;
            let bytes = frame.write().unwrap();
            let head = Head::read(bytes[..5].try_into().unwrap()).unwrap();
            match Self::take(to, head.frame(&bytes[5..]).unwrap()) {
                Todo::Nothing => {}
                Todo::Send(path) => frames += Self::send(to, from, &path, false),
                Todo::Again(path) => return frames + Self::send(from, to, &path, true),
            }
            next = match rest {
                Some(rest) => rest.next(from).unwrap(),
                None => None,
            };
        }
        frames
    }

    pub(super) fn take(to: &mut Sync, frame: Frame) -> Todo {
        match frame {
            Frame::Put(put) => to.put(put).unwrap(),
            Frame::PutMore(piece) => to.piece(piece).unwrap(),
            Frame::Gone(gone) => to.gone(&gone).unwrap(),
            other => panic!("{other:?} is no matter of files"),
        }
    }

    /// Nobody tells the other of what the other told.
    pub(super) fn is_quiet(&mut self) -> bool {
        self.worker_catches_up() + self.edge_catches_up() == 0
    }
}

impl Drop for Pair {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}
