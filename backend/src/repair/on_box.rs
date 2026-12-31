//! The box's hands in a repair.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use losos_redact::{Redactor, Source};
use losos_repair_core::{Ask, Book, Fault, Hands, Kind, Model, Proposal, Reply, Service};
use losos_states::State;

use super::fetch::Fetch;
use super::opencode::OpenCode;
use super::shelf::Shelf;
use super::undo::{Undo, UndoFile};
use super::OwnApi;
use crate::io_backend::IoLosos;
use crate::tag::Tag;

/// What a repair works with.
#[derive(losos_fields::Fields)]
#[fields(get(backend, api, tag))]
pub(crate) struct OnBox {
    backend: IoLosos,
    api: OwnApi,
    tag: Arc<Tag>,
    shelf: Shelf,
    undo: UndoFile,
    opencode: OpenCode,
    redactor: OnceLock<Redactor>,
    store: PathBuf,
}

impl OnBox {
    pub(crate) fn new(backend: IoLosos, api: OwnApi, tag: Arc<Tag>) -> Self {
        let state = backend.paths().state_file();
        let dir = state.parent().map_or_else(PathBuf::new, PathBuf::from);
        let store = backend.paths().store_file();
        Self {
            backend,
            api,
            tag,
            shelf: Shelf::open(dir.join("repair.json")),
            undo: UndoFile::at(dir.join("repair-undo.json")),
            opencode: OpenCode::from_env(),
            redactor: OnceLock::new(),
            store: store.parent().map_or_else(PathBuf::new, PathBuf::from),
        }
    }

    /// How the last start of a Store service went, written by its unit.
    pub(super) fn deploy_file(&self, id: &str) -> PathBuf {
        self.store.join("deploys").join(format!("{id}.json"))
    }

    /// Every service that does not work, and is not being started just now.
    pub(super) fn broken(&self) -> Vec<(Kind, String)> {
        let rows = self.api.services().into_iter();
        rows.filter(|row| row.state() == State::Failed)
            .filter(|row| !self.is_starting(row.kind(), row.id()))
            .map(|row| (row.kind(), row.id().clone()))
            .collect()
    }

    /// The service whose change nobody knows the outcome of yet.
    pub(super) fn unfinished(&self) -> Option<(Kind, String)> {
        let undo = self.undo.read()?;
        Some((undo.kind()?, undo.id().clone()))
    }

    /// Settings, hashed, so the same ones are known again.
    pub(super) fn mark(settings: &str) -> String {
        losos_cloud_core::util::Hex::text(&crate::box_id::BoxId::sha256(settings.as_bytes()))
    }

    fn change(&self, service: &Service, proposal: &Proposal) -> anyhow::Result<()> {
        let now = self.service(service.kind(), service.id());
        anyhow::ensure!(
            now.is_some_and(|now| now.mark() == service.mark()),
            "its settings changed while OpenCode was asked"
        );
        let (before, after) = match service.kind() {
            Kind::App => self.app_change(service.id(), proposal)?,
            Kind::Store => self.store_change(service, proposal)?,
        };
        let undo = Undo::new(service.kind().as_str().into(), service.id().clone(), before);
        self.undo.write(&undo)?;
        self.write(service.kind(), service.id(), &after)
            .inspect_err(|_| self.undo.remove())
    }

    fn write(&self, kind: Kind, id: &str, settings: &serde_json::Value) -> anyhow::Result<()> {
        match kind {
            Kind::App => self.write_app(settings),
            Kind::Store => self.write_store(id, settings),
        }
    }
}

impl Hands for OnBox {
    fn now(&self) -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_secs())
    }

    fn book<T>(&self, with: impl FnOnce(&mut Book) -> T) -> T {
        self.shelf.with(with)
    }

    fn service(&self, kind: Kind, id: &str) -> Option<Service> {
        let found = match kind {
            Kind::App => self.app(id),
            Kind::Store => self.store_service(id),
        };
        found
            .inspect_err(|error| tracing::warn!(id, ?error, "a service's settings do not read"))
            .ok()
            .flatten()
    }

    fn fetch(&self, ask: &Ask) -> (Reply, String) {
        Fetch::run(ask)
    }

    fn log(&self, service: &Service) -> String {
        self.log_of(service)
    }

    fn redact(&self, line: &str) -> String {
        self.redactor
            .get_or_init(|| Redactor::new(Source::Log))
            .line(line)
    }

    fn ask(&self, model: Model, prompt: &str) -> Result<String, Fault> {
        self.opencode.ask(model, prompt)
    }

    fn secret(&self, chars: usize) -> String {
        // 32 letters and digits, so each byte gives one with no bias.
        let letters = "abcdefghijkmnpqrstuvwxyz23456789".as_bytes();
        (0..chars)
            .map(|_| char::from(letters[usize::from(rand::random::<u8>()) % letters.len()]))
            .collect()
    }

    fn save(&self, service: &Service, proposal: &Proposal) -> Result<(), Fault> {
        self.change(service, proposal).map_err(|error| {
            tracing::warn!(id = %service.id(), ?error, "a repair could not be saved");
            Fault
        })
    }

    fn works(&self, kind: Kind, id: &str) -> bool {
        self.has_worked(kind, id)
    }

    fn forget(&self) {
        self.undo.remove();
    }

    fn restore(&self) {
        let Some(undo) = self.undo.read() else {
            return;
        };
        let Some(kind) = undo.kind() else {
            return;
        };
        if kind == Kind::App && self.is_edited_since(undo.id(), undo.before()) {
            tracing::info!(id = %undo.id(), "a person changed it since, so it stays as it is");
            return self.undo.remove();
        }
        match self.write(kind, undo.id(), undo.before()) {
            Ok(()) => self.undo.remove(),
            Err(error) => tracing::error!(id = %undo.id(), ?error, "the old settings are not back"),
        }
    }
}
