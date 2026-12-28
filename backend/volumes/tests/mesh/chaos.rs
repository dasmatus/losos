//! Boxes going off and coming back at random while writers come and go:
//! no flush that returned is ever lost, and an old writer never gets one
//! through once another box took over.

use std::collections::BTreeMap;
use std::time::Duration;

use crate::common::{Mesh, Wire};
use losos_volumes::writer::Writer;

/// A small random sequence, the same for the same seed.
struct Dice(u64);

type Disk = BTreeMap<u64, u8>;

/// The volume as its writers were told it is.
struct Run {
    mesh: Mesh,
    dice: Dice,
    writer: Option<Writer<Wire>>,
    old: Vec<Writer<Wire>>,
    /// What the last flush that returned left.
    kept: Disk,
    /// What a flush that never returned may have left.
    maybe: Vec<Disk>,
    /// What the present writer sees.
    seen: Disk,
    opened: usize,
}

impl Dice {
    fn roll(&mut self, sides: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % sides
    }
}

impl Run {
    async fn step(&mut self) {
        let name = format!("box{}", self.dice.roll(self.mesh.hosts().len() as u64));
        match self.dice.roll(10) {
            0 | 1 => self.mesh.cut(&name, true),
            2..=4 => self.mesh.cut(&name, false),
            5 => self.open(&name).await,
            6 => {
                if let Some(writer) = &self.writer {
                    writer.tend().await;
                }
            }
            _ => self.flush().await,
        }
    }

    async fn open(&mut self, name: &str) {
        let Ok(writer) = self.mesh.open(name).await else {
            return;
        };
        self.opened += 1;
        let places: Vec<u64> = (0..8).collect();
        let read = tokio::time::timeout(Duration::from_secs(5), writer.read(&places)).await;
        let read = read.expect("a majority is there").expect("ours");
        let found: Disk = (0..)
            .zip(read)
            .filter_map(|(index, data)| data.first().map(|byte| (index, *byte)))
            .collect();
        assert!(
            found == self.kept || self.maybe.contains(&found),
            "{found:?} is neither {:?} nor in {:?}",
            self.kept,
            self.maybe
        );
        self.maybe.clear();
        self.kept.clone_from(&found);
        self.seen = found;
        self.old.extend(self.writer.replace(writer));
        for late in &self.old {
            let _ = late.write(vec![(0, Mesh::block(255))]).await;
            let done = tokio::time::timeout(Duration::from_secs(5), late.flush()).await;
            assert!(!matches!(done, Ok(Ok(()))), "an old writer got through");
        }
        self.old.clear();
    }

    async fn flush(&mut self) {
        let Some(writer) = &self.writer else { return };
        let byte = u8::try_from(self.dice.roll(200) + 1).expect("small");
        let mut blocks = Vec::new();
        for _ in 0..=self.dice.roll(3) {
            let index = self.dice.roll(8);
            blocks.push((index, Mesh::block(byte)));
            self.seen.insert(index, byte);
        }
        writer.write(blocks).await.expect("nobody took over");
        let done = tokio::time::timeout(Duration::from_secs(5), writer.flush()).await;
        if let Ok(done) = done {
            done.expect("nobody took over");
            self.kept.clone_from(&self.seen);
        } else {
            // As if the writer's box lost power while the flush waited.
            self.maybe.push(self.seen.clone());
            self.writer = None;
        }
    }
}

#[tokio::test(start_paused = true)]
async fn no_flush_that_returned_is_lost() {
    let mut opened = 0;
    for seed in 1..=60 {
        let mut run = Run {
            mesh: Mesh::leased(if seed % 3 == 0 { 5 } else { 3 }, Duration::ZERO),
            dice: Dice(seed * 0x9E37_79B9),
            writer: None,
            old: Vec::new(),
            kept: Disk::new(),
            maybe: Vec::new(),
            seen: Disk::new(),
            opened: 0,
        };
        for _ in 0..80 {
            run.step().await;
        }
        opened += run.opened;
    }
    assert!(
        opened > 200,
        "the runs opened the volume only {opened} times"
    );
}
