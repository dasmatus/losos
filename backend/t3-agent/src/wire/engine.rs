//! The one loop both ends run. It decides alone what is sent and written,
//! one thing after the other, so an order holds: before anything read here
//! is sent, every file that changed before it was read is in the queue.

mod taking;

use std::collections::VecDeque;

use losos_t3_core::{Broken, FilePath, Frame, Limit, Wait};
use tokio::sync::mpsc::{Receiver, UnboundedReceiver};
use tokio::time::{interval, timeout, Instant, Interval, MissedTickBehavior};

use super::connection::Connection;
use super::outbox::Outbox;
use super::streams::{Note, Read, Streams};
use crate::files::Sync;
use taking::Purpose;

/// Something the session has to decide on.
#[derive(Debug)]
pub(crate) enum Event {
    /// A frame that is no matter of files and streams alone.
    Frame(Frame),
    /// Something read here. What changed before it is on its way.
    Read(Read),
    /// Something that happened here.
    Note(Note),
    /// The other end is gone.
    Lost,
}

/// A session's connection, files, streams and queue.
pub(crate) struct Engine {
    connection: Connection,
    sync: Sync,
    outbox: Outbox,
    streams: Streams,
    reads: Receiver<Read>,
    notes: UnboundedReceiver<Note>,
    /// Frames that wait for a file that has to come again.
    held: VecDeque<Frame>,
    /// How much they hold.
    weight: usize,
    again: u32,
    paused: bool,
    beat: Interval,
    heard: Instant,
}

impl Engine {
    pub(crate) fn new(connection: Connection, sync: Sync) -> Self {
        let (streams, reads, notes) = Streams::new();
        let mut beat = interval(Wait::Beat.long());
        beat.set_missed_tick_behavior(MissedTickBehavior::Delay);
        Self {
            connection,
            sync,
            outbox: Outbox::default(),
            streams,
            reads,
            notes,
            held: VecDeque::new(),
            weight: 0,
            again: 0,
            paused: true,
            beat,
            heard: Instant::now(),
        }
    }

    pub(crate) fn sync(&mut self) -> &mut Sync {
        &mut self.sync
    }

    pub(crate) fn streams(&mut self) -> &mut Streams {
        &mut self.streams
    }

    /// Say why the session cannot go on, and hang up. The files stay as
    /// they are, whatever is still on its way.
    pub(crate) async fn fail(self, words: String) {
        let end = self.connection.end(Frame::Failed(words));
        let _ = timeout(Wait::Ending.long(), end).await;
    }

    /// Send a frame behind everything that is waiting.
    pub(crate) fn send(&mut self, frame: Frame) {
        self.outbox.push(frame);
    }

    /// Send a frame ahead of everything that is waiting.
    pub(crate) fn send_first(&mut self, frame: Frame) {
        self.outbox.push_first(frame);
    }

    /// Send what a path is, behind everything that is waiting.
    pub(crate) fn send_path(&mut self, path: FilePath) {
        self.outbox.push_path(path, false);
    }

    /// Whether to leave what can be read here where it is for now.
    pub(crate) fn pause(&mut self, paused: bool) {
        self.paused = paused;
    }

    /// Keep a frame until the file it may rest on has come once more.
    fn hold(&mut self, frame: Frame) -> Result<(), Broken> {
        self.weight += frame.write()?.len() + 128;
        if self.weight > Limit::Held.bytes() {
            return Err(Broken::TooMuch);
        }
        self.held.push_back(frame);
        Ok(())
    }

    /// Look at every file once more, whatever the kernel told.
    ///
    /// # Errors
    /// A folder cannot be read.
    pub(crate) fn look_again(&mut self) -> anyhow::Result<()> {
        for path in self.sync.rescan()? {
            self.send_path(path);
        }
        Ok(())
    }

    fn look(&mut self) -> anyhow::Result<()> {
        for path in self.sync.changes()? {
            self.send_path(path);
        }
        Ok(())
    }

    /// Keep files, streams and queue going until something needs a decision.
    ///
    /// # Errors
    /// The other end broke the rules, or the disk fails.
    pub(crate) async fn next(&mut self) -> anyhow::Result<Event> {
        loop {
            while self.again == 0 {
                let Some(frame) = self.held.pop_front() else {
                    self.weight = 0;
                    break;
                };
                if let Some(frame) = self.take(frame)? {
                    return Ok(Event::Frame(frame));
                }
            }
            let room = self.connection.room();
            let (keeps_up, idle) = (self.streams.keep_up(), self.outbox.is_empty());
            let drained = self.streams.drained();
            tokio::select! {
                Some(note) = self.notes.recv() => return Ok(Event::Note(note)),
                frame = self.connection.receive(), if keeps_up => {
                    let Some(frame) = frame? else {
                        return Ok(Event::Lost);
                    };
                    self.heard = Instant::now();
                    if self.again > 0 && Self::waits(&frame) {
                        self.hold(frame)?;
                    } else if let Some(frame) = self.take(frame)? {
                        return Ok(Event::Frame(frame));
                    }
                }
                room = room, if !idle => {
                    let Some(room) = room else {
                        return Ok(Event::Lost);
                    };
                    if let Some(frame) = self.outbox.next(&mut self.sync)? {
                        room.send(&frame)?;
                    }
                }
                Some(read) = self.reads.recv(), if idle && !self.paused => {
                    self.look()?;
                    return Ok(Event::Read(read));
                }
                () = self.sync.restless(), if idle && !self.paused => self.look()?,
                () = drained.notified(), if !keeps_up => {}
                tick = self.beat.tick() => {
                    // While this end does not listen, or was busy with a
                    // large folder, it hears nothing.
                    if !keeps_up || tick.elapsed() > Wait::Beat.long() / 4 {
                        self.heard = Instant::now();
                    } else if self.heard.elapsed() > Wait::Lost.long() {
                        return Ok(Event::Lost);
                    }
                    self.send_first(Frame::Barrier(Purpose::Beat as u32));
                }
            }
        }
    }
}
