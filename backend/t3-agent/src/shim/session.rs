//! One agent's session, as T3 Code sees it.

use std::collections::{BTreeMap, BTreeSet};
use std::net::Ipv4Addr;

use anyhow::{bail, Context as _};
use losos_t3_core::{
    Agent, FilePath, FolderScan, Frame, PortScan, Root, Side, Sort, Start, Stream,
};

use super::config::Config;
use super::door::Door;
use super::ending::Ending;
use super::lineage::Lineage;
use super::opening::Opening;
use super::project::Project;
use super::signals::Signals;
use crate::files::Sync;
use crate::home::Home;
use crate::wire::{Engine, Event, Listener, Note, Read};

/// The state of a session on the edge.
pub(crate) struct Session {
    engine: Engine,
    opening: Opening,
    home: FilePath,
    agent: Agent,
    lineage: Lineage,
    /// Whether the agent runs.
    ready: bool,
    /// T3 Code's ports the agent may reach.
    ports: BTreeSet<u16>,
    scans: BTreeMap<Stream, (FolderScan, PortScan)>,
    /// The number of the next connection made here. The worker's are odd.
    next: u32,
}

impl Session {
    /// Run the agent of `start` on a box and say how it ended.
    ///
    /// # Errors
    /// No box takes it, or the box is lost.
    pub(crate) async fn run(
        config: &Config,
        home: FilePath,
        start: Start,
    ) -> anyhow::Result<Ending> {
        let agent = start.agent();
        let folder = FilePath::new(start.folder()).ok();
        let project = folder.map(|folder| Project::of(&home, &folder));
        let project = project.unwrap_or_default();
        let key = agent.key(project.first().map(Root::path));
        let mut roots = agent.folders(&home, |name| std::env::var(name).ok())?;
        for folder in config.folders() {
            roots.push(Root::new(FilePath::new(folder.as_str())?, Sort::Agent));
        }
        roots.extend(project);
        if Agent::asks_version(start.arguments()) {
            roots.clear();
        }
        let connection = Door::connect(config.door(), key).await?;
        let sync = Sync::open(Side::Edge, &Home::new(home.clone()))?;
        let mut session = Self {
            engine: Engine::new(connection, sync),
            opening: Opening::default(),
            home,
            agent,
            lineage: Lineage::find(),
            ready: false,
            ports: BTreeSet::new(),
            scans: BTreeMap::new(),
            next: 16,
        };
        Signals::catch(&session.engine.streams().notes())?;
        session.begin(start, roots)?;
        session.serve().await
    }

    fn begin(&mut self, start: Start, roots: Vec<Root>) -> anyhow::Result<()> {
        if let Some(port) = self.agent.port(start.arguments()) {
            Listener::alone(port, self.engine.streams().reads())
                .with_context(|| format!("listening on port {port}"))?;
        }
        let texts = start.arguments().iter().map(String::as_str);
        let texts = texts.chain(start.variables().map(|(_, value)| value));
        let named: BTreeSet<u16> = texts.flat_map(PortScan::whole).collect();
        let own = self.agent.port(start.arguments());
        self.ports = named
            .into_iter()
            .filter(|port| Some(*port) != own && self.lineage.listens(*port))
            .collect();
        let start = start.ports(self.ports.iter().copied());
        self.opening
            .begin(&mut self.engine, roots, vec![Frame::Start(start)])
    }

    async fn serve(mut self) -> anyhow::Result<Ending> {
        self.engine
            .streams()
            .sink(Stream::Output, tokio::io::stdout());
        self.engine
            .streams()
            .sink(Stream::Errors, tokio::io::stderr());
        loop {
            match self.engine.next().await? {
                Event::Frame(Frame::Exit(exit)) => {
                    let own = [Stream::Output, Stream::Errors];
                    self.engine.streams().finish(&own).await;
                    return Ok(exit.into());
                }
                Event::Frame(Frame::Failed(words)) => bail!(words),
                Event::Frame(frame) => self.frame(frame)?,
                Event::Read(read) => self.read(read)?,
                Event::Note(Note::Signal(number)) => {
                    self.engine.send_first(Frame::Signal(number));
                }
                Event::Note(Note::Broken(stream)) => {
                    self.engine.send(Frame::End(stream));
                }
                Event::Note(Note::Exited(_) | Note::Cleared) => {}
                Event::Lost => bail!("the box this agent ran on is gone"),
            }
        }
    }

    fn frame(&mut self, frame: Frame) -> anyhow::Result<()> {
        match frame {
            Frame::Have(have) => self.opening.have(have)?,
            Frame::BarrierDone(number) => self.opening.end(&mut self.engine, number),
            Frame::Ready if !self.ready => {
                self.ready = true;
                let streams = self.engine.streams();
                streams.source(Stream::Input, tokio::io::stdin());
                self.engine.pause(!self.opening.is_done());
            }
            Frame::Dial(number, port) => {
                let stream = Stream::Port(number);
                if self.ports.contains(&port) && self.engine.streams().has_room(stream) {
                    self.engine
                        .streams()
                        .dial(stream, Ipv4Addr::LOCALHOST, port);
                } else {
                    self.engine.send(Frame::End(stream));
                }
            }
            Frame::End(_) => {}
            _ => bail!("the box sent something only the edge may send"),
        }
        Ok(())
    }

    fn read(&mut self, read: Read) -> anyhow::Result<()> {
        match read {
            Read::Bytes(stream, bytes) => {
                let agent = self.agent;
                let (folders, ports) = self
                    .scans
                    .entry(stream)
                    .or_insert_with(|| (FolderScan::new(agent), PortScan::default()));
                let folders = folders.read(&bytes);
                for port in ports.read(&bytes) {
                    if !self.ports.contains(&port) && self.lineage.listens(port) {
                        self.ports.insert(port);
                        self.engine.send(Frame::Listen(port));
                    }
                }
                let roots = folders
                    .iter()
                    .flat_map(|folder| Project::of(&self.home, folder))
                    .collect();
                let then = vec![Frame::Bytes(stream, bytes)];
                self.opening.begin(&mut self.engine, roots, then)?;
            }
            Read::End(stream) => {
                self.scans.remove(&stream);
                self.engine.send(Frame::End(stream));
            }
            Read::Accepted(port, connection) => {
                let stream = Stream::Port(self.next);
                // Too many: it is closed again.
                if !self.engine.streams().has_room(stream) {
                    return Ok(());
                }
                self.engine.send(Frame::Dial(self.next, port));
                self.next += 2;
                self.engine.streams().accept(stream, connection);
            }
        }
        Ok(())
    }
}
