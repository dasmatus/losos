//! Boxes that one edge gateway lists to each other.

use std::path::Path;
use std::sync::Arc;

use losos_hivemind_server::peers::Peer;
use losos_hivemind_server::public::PublicBytes;
use losos_hivemind_server::service::Service;
use losos_volumes::placing::Places;
use losos_volumes::record::Record;
use losos_volumes::relay::{Hivemind, Relay};
use losos_volumes::writer::Writer;

use crate::common::Running;

/// A box and the service it runs.
pub(crate) struct Member(Running, Arc<Service>);

impl Member {
    /// The box itself, to ask over its control socket.
    pub(crate) fn running(&self) -> &Running {
        &self.0
    }

    pub(crate) async fn start(dir: &Path, name: &str) -> Self {
        let (running, service) = Running::started(dir, name).await;
        Self(running, service)
    }

    /// Have an edge gateway list `boxes` to this one, with the addresses
    /// they have here.
    pub(crate) async fn list(&self, boxes: &[Self]) {
        let peers: Vec<Peer> = boxes.iter().map(Self::card).collect();
        let listed = self.1.index().set_pool("ab12ab12ab12ab12", &peers);
        listed.await.expect("listed");
    }

    pub(crate) fn card(&self) -> Peer {
        Peer::build()
            .name(self.1.name().clone())
            .public(PublicBytes::encode(&self.1.signer().public()))
            .url(self.0.url().clone())
            .done()
    }
}

pub(crate) struct Boxes(Vec<Member>);

impl Boxes {
    pub(crate) fn all(&self) -> &[Member] {
        &self.0
    }

    /// These boxes, each listed to every other.
    pub(crate) async fn listed(dir: &Path, names: &[&str]) -> Self {
        let mut all = Vec::new();
        for name in names {
            all.push(Member::start(dir, name).await);
        }
        for one in &all {
            one.list(&all).await;
        }
        Self(all)
    }

    pub(crate) async fn look(dir: &Path, name: &str) -> Places {
        let socket = dir.join(format!("{name}.volumes.sock"));
        Places::look(Hivemind::new(socket)).await.expect("answers")
    }

    pub(crate) async fn open(places: &Places, record: &Record) -> Writer<Relay> {
        let links = places.links(record).into_iter().map(Arc::new).collect();
        let opened = Writer::open(record.clone(), places.me().name(), links).await;
        opened.expect("open")
    }

    pub(crate) fn files(dir: &Path, name: &str) -> Vec<String> {
        let files = std::fs::read_dir(dir.join(format!("{name}.volumes"))).expect("folder");
        let names = files.map(|file| file.expect("file").file_name());
        let names = names.filter_map(|name| name.into_string().ok());
        let mut names: Vec<String> = names.filter(|name| name.ends_with(".volume")).collect();
        names.sort();
        names
    }
}
