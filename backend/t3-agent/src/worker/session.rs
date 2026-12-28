//! One agent's session in the machine.

use std::collections::BTreeSet;
use std::net::Ipv4Addr;

use anyhow::bail;
use losos_t3_core::{Exit, Frame, Have, Root, Side, Start, Stream, Wait};
use tokio::net::TcpStream;
use tokio::time::sleep;

use super::agent::Agent;
use super::env::EnvRunner;
use super::locks::Locks;
use super::settings::Settings;
use crate::files::Sync;
use crate::home::Home;
use crate::wire::{Connection, Engine, Event, Listener, Note, Read};

/// The state of a session on a box.
pub(crate) struct Session {
    engine: Engine,
    home: Home,
    loopback: Ipv4Addr,
    locks: Locks,
    agent: Option<Agent>,
    /// Which of the agent's outputs are still open.
    open: BTreeSet<Stream>,
    exit: Option<Exit>,
    cleared: u8,
    /// The number of the next connection made here. The edge's are even.
    next: u32,
}

impl Session {
    /// Serve the edge until it hangs up, and leave nothing running.
    ///
    /// # Errors
    /// The home folder cannot be used.
    pub(crate) async fn run(connection: TcpStream, settings: &Settings) -> anyhow::Result<()> {
        let home = settings.home();
        let (read, write) = connection.into_split();
        let sync = Sync::open(Side::Worker, home)?;
        let mut session = Self {
            engine: Engine::new(Connection::new(read, write), sync),
            home: home.clone(),
            loopback: settings.loopback(),
            locks: Locks::new(home)?,
            agent: None,
            open: BTreeSet::new(),
            exit: None,
            cleared: 0,
            next: 17,
        };
        let served = session.serve().await;
        let Self { engine, agent, .. } = session;
        if let Err(error) = &served {
            // The edge tells T3 Code why, if it still listens.
            engine.fail(format!("{error:#}")).await;
        }
        if let Some(agent) = agent {
            agent.leftovers().end().await;
        }
        served
    }

    async fn serve(&mut self) -> anyhow::Result<()> {
        loop {
            match self.engine.next().await? {
                Event::Frame(frame) => self.frame(frame).await?,
                Event::Read(read) => self.read(read),
                Event::Note(note) => self.note(note),
                Event::Lost => return Ok(()),
            }
            self.end_well()?;
        }
    }

    async fn frame(&mut self, frame: Frame) -> anyhow::Result<()> {
        match frame {
            Frame::Root(root, digest) => self.open(&root, &digest).await?,
            Frame::Barrier(_) => self.locks.settle()?,
            Frame::Start(start) if self.agent.is_none() => self.start(&start)?,
            Frame::Signal(number) => {
                if let (Some(agent), None) = (&self.agent, self.exit) {
                    agent.signal(number);
                }
            }
            Frame::Listen(port) => self.listen(port),
            Frame::Dial(number, port) => {
                let stream = Stream::Port(number);
                if self.engine.streams().has_room(stream) {
                    self.engine.streams().dial(stream, self.loopback, port);
                } else {
                    self.engine.send(Frame::End(stream));
                }
            }
            Frame::End(stream) => {
                self.open.remove(&stream);
            }
            Frame::EnvAsk(ask) if self.agent.is_none() => {
                let answer = EnvRunner::run(&ask, &self.home).await;
                self.engine.send(Frame::EnvAnswer(answer));
            }
            _ => bail!("the edge sent something only a box may send"),
        }
        Ok(())
    }

    async fn open(&mut self, root: &Root, digest: &[u8; 32]) -> anyhow::Result<()> {
        let shared = self.locks.open(root.path()).await?;
        let mine = self.engine.sync().add(root)?;
        // Alike: then the edge already knows all of it.
        if mine.digest() != *digest {
            for have in Have::of(root.path(), shared, &mine) {
                self.engine.send(Frame::Have(have));
            }
        }
        Ok(())
    }

    fn start(&mut self, start: &Start) -> anyhow::Result<()> {
        // Before the agent runs: it may connect at once.
        for port in start.carried() {
            self.listen(port);
        }
        let agent = Agent::start(start, &self.home, self.engine.streams())?;
        self.agent = Some(agent);
        self.open.extend([Stream::Output, Stream::Errors]);
        self.engine.send(Frame::Ready);
        self.engine.pause(false);
        Ok(())
    }

    fn listen(&mut self, port: u16) {
        let reads = self.engine.streams().reads();
        if let Err(error) = Listener::shared(self.loopback, port, reads) {
            // The agent runs without that one address.
            eprintln!("losos-t3-worker: carrying port {port}: {error}");
        }
    }

    fn read(&mut self, read: Read) {
        match read {
            Read::Bytes(stream, bytes) => self.engine.send(Frame::Bytes(stream, bytes)),
            Read::End(stream) => {
                self.open.remove(&stream);
                self.engine.send(Frame::End(stream));
            }
            Read::Accepted(port, connection) => {
                let stream = Stream::Port(self.next);
                // Too many: it is closed again.
                if !self.engine.streams().has_room(stream) {
                    return;
                }
                self.engine.send(Frame::Dial(self.next, port));
                self.next += 2;
                self.engine.streams().accept(stream, connection);
            }
        }
    }

    fn note(&mut self, note: Note) {
        match note {
            Note::Exited(exit) => {
                self.exit = Some(exit);
                let notes = self.engine.streams().notes();
                let leftovers = self.agent.as_ref().map(Agent::leftovers);
                tokio::spawn(async move {
                    if let Some(leftovers) = leftovers {
                        leftovers.end().await;
                    }
                    let _ = notes.send(Note::Cleared);
                    // Somebody out of reach may still hold the output.
                    sleep(Wait::Ending.long()).await;
                    let _ = notes.send(Note::Cleared);
                });
            }
            Note::Cleared => self.cleared += 1,
            Note::Broken(stream) => self.engine.send(Frame::End(stream)),
            Note::Signal(_) => {}
        }
    }

    /// Once the agent has ended, nothing it left runs and all it said is on
    /// its way, look at the files a last time and say how it ended.
    fn end_well(&mut self) -> anyhow::Result<()> {
        let ready = self.cleared > 1 || (self.cleared == 1 && self.open.is_empty());
        let Some(exit) = self.exit.filter(|_| ready) else {
            return Ok(());
        };
        self.engine.look_again()?;
        self.engine.send(Frame::Exit(exit));
        // Only once: the edge hangs up when it has read it.
        self.exit = None;
        self.cleared = 0;
        self.agent = None;
        Ok(())
    }
}
