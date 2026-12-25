//! Boxes in memory, each a real shelf in a folder of its own, joined by
//! links a test can cut.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use losos_volumes::block::Version;
use losos_volumes::link::Link;
use losos_volumes::message::{Holder, Message, Reply, Request};
use losos_volumes::record::Record;
use losos_volumes::shelf::Shelf;
use losos_volumes::store::Store;
use losos_volumes::timer::Timer;
use losos_volumes::writer::Writer;

/// One box: its copies, and whether it is off.
pub(crate) struct Host {
    pub(crate) name: String,
    pub(crate) shelf: Shelf,
    off: AtomicBool,
    /// Whether it goes off right after its next promise.
    fades: AtomicBool,
}

/// The way from one box to another.
pub(crate) struct Wire {
    from: String,
    to: Arc<Host>,
}

pub(crate) struct Mesh {
    pub(crate) hosts: Vec<Arc<Host>>,
    pub(crate) record: Record,
    dir: tempfile::TempDir,
}

impl Wire {
    pub(crate) fn new(from: &str, to: &Arc<Host>) -> Self {
        Self {
            from: from.into(),
            to: to.clone(),
        }
    }
}

impl Link for Wire {
    type Clock = Timer;

    fn box_name(&self) -> &str {
        &self.to.name
    }

    async fn ask(&self, asked: Message<Request>) -> anyhow::Result<Message<Reply>> {
        anyhow::ensure!(!self.to.off.load(Ordering::SeqCst), "off");
        let bytes = asked.encode()?;
        tokio::task::yield_now().await;
        let promised = matches!(asked.head, Request::Promise { .. });
        let answer = self.to.shelf.answer(&self.from, Message::decode(&bytes)?);
        if promised && self.to.fades.swap(false, Ordering::SeqCst) {
            self.to.off.store(true, Ordering::SeqCst);
        }
        Ok(answer)
    }
}

impl Mesh {
    /// `count` boxes, each with a copy of one volume.
    pub(crate) fn new(count: usize) -> Self {
        Self::leased(count, Duration::from_millis(300))
    }

    /// Boxes that give a silent writer up after `lease`.
    pub(crate) fn leased(count: usize, lease: Duration) -> Self {
        Self::bare(count, lease, 64).with_copies()
    }

    /// Boxes with a copy each of a volume of `blocks`.
    pub(crate) fn sized(count: usize, blocks: u64) -> Self {
        Self::bare(count, Duration::from_millis(300), blocks).with_copies()
    }

    /// Boxes with no copy yet.
    pub(crate) fn empty(count: usize) -> Self {
        Self::bare(count, Duration::from_millis(300), 64)
    }

    fn bare(count: usize, lease: Duration, blocks: u64) -> Self {
        let dir = tempfile::tempdir().expect("dir");
        let hosts: Vec<Arc<Host>> = (0..count)
            .map(|at| Host::at(dir.path(), at, lease))
            .collect();
        let record = Record {
            name: "db".into(),
            id: "1".into(),
            blocks,
            boxes: hosts.iter().map(|host| host.name.clone()).collect(),
        };
        Self { hosts, record, dir }
    }

    fn with_copies(self) -> Self {
        for host in &self.hosts {
            let create = Request::Create {
                record: self.record.clone(),
            };
            let made = host.shelf.answer("box0", create.into()).head;
            assert!(matches!(made, Reply::Done { .. }), "{made:?}");
        }
        self
    }

    pub(crate) fn folder(&self) -> &Path {
        self.dir.path()
    }

    /// The stamp and place of every block in the copy's files on `name`.
    pub(crate) fn stamps(&self, name: &str) -> Vec<(Version, u64)> {
        let left = tempfile::tempdir().expect("dir");
        for file in ["db.volume", "db.volume-wal"] {
            let from = self.folder().join(name).join(file);
            // There may be no log; without its tables the copy will not open.
            std::fs::copy(from, left.path().join(file)).ok();
        }
        let mut store = Store::open(&left.path().join("db.volume")).expect("a copy");
        store.be_whole().expect("all of it");
        let mut all: Vec<(Version, u64)> = Vec::new();
        loop {
            let page = store.stamps(all.last().copied().unwrap_or_default());
            let page = page.expect("a page");
            if page.is_empty() {
                return all;
            }
            all.extend(page.iter().map(|block| (block.stamp, block.index)));
        }
    }

    pub(crate) fn block(byte: u8) -> Vec<u8> {
        vec![byte; 4096]
    }

    pub(crate) async fn open(&self, name: &str) -> anyhow::Result<Writer<Wire>> {
        let wires = self.hosts.iter().map(|host| {
            Arc::new(Wire {
                from: name.into(),
                to: host.clone(),
            })
        });
        Writer::open(self.record.clone(), name, wires.collect()).await
    }

    fn host(&self, name: &str) -> &Host {
        let mut hosts = self.hosts.iter();
        hosts.find(|host| host.name == name).expect("a box")
    }

    pub(crate) fn cut(&self, name: &str, off: bool) {
        self.host(name).off.store(off, Ordering::SeqCst);
    }

    /// Switch `name` off as soon as it has given its next promise.
    pub(crate) fn fade(&self, name: &str) {
        self.host(name).fades.store(true, Ordering::SeqCst);
    }

    /// The boxes' leases run on real time, short ones here.
    pub(crate) fn lease_ends() {
        std::thread::sleep(Duration::from_millis(400));
    }

    /// Have the copy on `name` promise itself to `thief`, as an opening
    /// that got no majority leaves it.
    pub(crate) fn steal(&self, name: &str, thief: &str) {
        std::thread::sleep(Duration::from_millis(400));
        let volume = Holder {
            name: self.record.name.clone(),
            id: self.record.id.clone(),
            writer: thief.into(),
            epoch: 2,
        };
        let promise = Request::Promise { volume, over: 1 };
        let answer = self.host(name).shelf.answer(thief, promise.into()).head;
        assert!(matches!(answer, Reply::Done { .. }), "{answer:?}");
    }
}

impl Host {
    pub(crate) fn at(dir: &Path, at: usize, lease: Duration) -> Arc<Self> {
        let name = format!("box{at}");
        let root = dir.join(&name);
        std::fs::create_dir(&root).expect("folder");
        Arc::new(Self {
            name,
            shelf: Shelf::new(root, lease),
            off: AtomicBool::new(false),
            fades: AtomicBool::new(false),
        })
    }
}
