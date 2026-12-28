//! Copies stay promised to the writer of a mounted volume while a bad box
//! keeps it busy, and are free as soon as it lets go.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use losos_volumes::block::{Block, Version};
use losos_volumes::link::Link;
use losos_volumes::message::{Holder, Message, Reply, Request};
use losos_volumes::state::State;
use losos_volumes::timer::Timer;
use losos_volumes::writer::Writer;

use crate::common::{Mesh, Wire};

/// A box that, once it lies, always has one more stamp to tell, slowly.
struct Slow {
    wire: Wire,
    lies: Arc<AtomicBool>,
}

impl Link for Slow {
    type Clock = Timer;

    fn box_name(&self) -> &str {
        self.wire.box_name()
    }

    async fn ask(&self, asked: Message<Request>) -> anyhow::Result<Message<Reply>> {
        let Request::Stamps { after, .. } = asked.head() else {
            return self.wire.ask(asked).await;
        };
        if !self.lies.load(Ordering::SeqCst) {
            return self.wire.ask(asked).await;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
        let next = Version::new(after.0.number() + 1);
        Ok(Message::new(
            Reply::Blocks,
            vec![Block::new(0, next, Vec::new())],
        ))
    }
}

/// Five boxes, box4 writing. box0 lies, and box4's own copy is out of step
/// behind it. Nothing is written any more.
struct Busy {
    mesh: Mesh,
    writer: Arc<Writer<Slow>>,
}

impl Busy {
    async fn new() -> Self {
        let mesh = Mesh::leased(5, Duration::from_secs(2));
        let ports = mesh.hosts().iter().enumerate().map(|(at, host)| {
            Arc::new(Slow {
                wire: Wire::new("box4", host),
                lies: Arc::new(AtomicBool::new(at == 0)),
            })
        });
        let opened = Writer::open(mesh.record().clone(), "box4", ports.collect()).await;
        let writer = Arc::new(opened.expect("open"));
        mesh.cut("box0", true);
        mesh.cut("box4", true);
        let block = vec![(1, Mesh::block(1))];
        writer.write(block).await.expect("write");
        writer.flush().await.expect("three are a majority");
        mesh.cut("box0", false);
        mesh.cut("box4", false);
        Self { mesh, writer }
    }

    /// Keep it for longer than the lease, then have it lost and see the
    /// keeping end, though box0's list never does.
    async fn keep(&self, looked: impl FnOnce(&Self)) {
        let writer = self.writer.clone();
        let keeping = tokio::spawn(async move { writer.keep(Duration::from_millis(100)).await });
        tokio::time::sleep(Duration::from_secs(4)).await;
        looked(self);
        self.writer.give_up();
        let ended = tokio::time::timeout(Duration::from_secs(20), keeping).await;
        ended.expect("it ends").expect("task");
    }
}

impl Mesh {
    fn seen(&self, at: usize) -> State {
        let name = self.record().name().clone();
        let host = &self.hosts()[at];
        match host
            .shelf()
            .answer("box9", Request::Find { name }.into())
            .into_head()
        {
            Reply::Found { state: Some(state) } => state,
            other => panic!("{other:?}"),
        }
    }

    fn writers(&self) -> Vec<Option<String>> {
        let all = 0..self.hosts().len();
        all.map(|at| self.seen(at).into_writer()).collect()
    }
}

#[tokio::test]
async fn copies_in_step_stay_leased_through_an_endless_catch_up() {
    let busy = Busy::new().await;
    busy.keep(|busy| {
        assert_eq!(busy.writer.in_step(), ["box1", "box2", "box3"]);
        let writers = busy.mesh.writers();
        assert_eq!(writers[1..4], ["box4"; 3].map(|name| Some(name.into())));
    })
    .await;
}

#[tokio::test]
async fn a_copy_that_stays_out_of_step_stays_leased() {
    let busy = Busy::new().await;
    busy.keep(|busy| {
        assert_eq!(busy.writer.in_step(), ["box1", "box2", "box3"]);
        assert_eq!(busy.mesh.writers()[4], Some("box4".into()));
    })
    .await;
}

#[tokio::test]
async fn a_release_frees_the_copies_out_of_step_too() {
    let busy = Busy::new().await;
    busy.writer.renew().await;
    assert_eq!(busy.mesh.writers(), vec![Some("box4".to_string()); 5]);
    busy.writer.release().await;
    assert_eq!(busy.mesh.writers(), vec![None; 5]);
    busy.writer.renew().await;
    assert_eq!(busy.mesh.writers(), vec![None; 5], "it is over");
}

#[test]
fn a_renewal_that_comes_after_the_release_leases_nothing() {
    let mesh = Mesh::leased(1, Duration::from_secs(3600));
    let volume = Holder::build()
        .name(mesh.record().name().clone())
        .id(mesh.record().id().clone())
        .writer("box0".into())
        .epoch(1)
        .done();
    let ask = |asked: Request| {
        let answer = mesh.hosts()[0]
            .shelf()
            .answer("box0", asked.into())
            .into_head();
        assert!(matches!(answer, Reply::Done { .. }), "{answer:?}");
    };
    let promise = |volume: &Holder, over| Request::Promise {
        volume: volume.clone(),
        over,
    };
    let renew = Request::Renew {
        volume: volume.clone(),
    };
    ask(promise(&volume, 0));
    ask(renew.clone());
    assert_eq!(mesh.writers(), [Some("box0".into())]);
    ask(Request::Release {
        volume: volume.clone(),
    });
    ask(renew);
    assert_eq!(mesh.writers(), [None]);
    ask(promise(&volume.with_epoch(2), 1));
    assert_eq!(mesh.writers(), [Some("box0".into())], "mounted again");
}

#[tokio::test(start_paused = true)]
async fn a_renewal_follows_the_epoch_and_takes_no_promise_back() {
    let mesh = Mesh::new(3);
    let writer = mesh.open("box0").await.expect("open");
    mesh.steal("box2", "box1");
    Mesh::lease_ends();
    writer.renew().await;
    let there = mesh.seen(2);
    assert_eq!(*there.writer(), None);
    assert_eq!(there.promised(), "box1");
    assert_eq!(writer.in_step(), ["box0", "box1", "box2"], "not judged");

    // The writer moves past the other box's epoch to get the copy back.
    writer.tend().await;
    writer.tend().await;
    assert_eq!(mesh.seen(2).epoch(), 3);
    Mesh::lease_ends();
    writer.renew().await;
    assert_eq!(mesh.writers(), vec![Some("box0".to_string()); 3]);
}
