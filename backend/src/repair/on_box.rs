//! The box's hands in a repair.

use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use losos_redact::{Redactor, Source};
use losos_repair_core::{
    Ask, Book, Fault, Hands, Kind, Model, ProjectFile, Proposal, Reply, Service,
};
use losos_states::State;
use serde_json::Value;

use super::fetch::Fetch;
use super::opencode::OpenCode;
use super::shelf::Shelf;
use super::undo::UndoFile;
use super::OwnApi;
use crate::io_backend::IoLosos;
use crate::tag::Tag;

/// What a repair works with.
#[derive(losos_fields::Fields)]
#[fields(get(backend, api, tag, undo))]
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
        Self::saved(service, self.change(service, proposal))
    }

    fn settled(&self, service: &Service) -> Option<Value> {
        self.settled_file(service)
            .inspect_err(|error| tracing::info!(id = %service.id(), ?error, "no file to fit to"))
            .ok()
    }

    fn read(&self, text: &str) -> Option<Value> {
        Self::read(text).ok()
    }

    fn fits(&self, service: &Service, compose: &Value) -> bool {
        self.check(service, compose)
            .inspect_err(|error| tracing::info!(id = %service.id(), %error, "a project's file"))
            .is_ok()
    }

    fn adopt(&self, service: &Service, file: &ProjectFile) -> Result<(), Fault> {
        Self::saved(service, self.run_project(service, file))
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
        let done = match undo.project() {
            Some(revision) => self.drop_project(undo.id(), revision),
            None => self.write(kind, undo.id(), undo.before()),
        };
        match done {
            Ok(()) => self.undo.remove(),
            Err(error) => tracing::error!(id = %undo.id(), ?error, "the old settings are not back"),
        }
    }
}
