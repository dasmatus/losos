//! What a repair needs done: the box does it, the tests pretend to.

use alloc::string::String;

use serde_json::Value;

use super::{Ask, Book, Kind, Model, ProjectFile, Proposal, Reply, Service};

/// Something the box could not do. It has written why to its own log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the box could not do it")]
pub struct Fault;

/// The box's part of a repair.
pub trait Hands {
    /// Unix seconds.
    fn now(&self) -> u64;

    /// Reads or changes the book, and writes a change down.
    fn book<T>(&self, with: impl FnOnce(&mut Book) -> T) -> T;

    /// The service, or nothing when it is gone or its settings are a file a
    /// repair may not touch.
    fn service(&self, kind: Kind, id: &str) -> Option<Service>;

    /// Makes one request to a registry or a page anyone can open: its answer and the answer's body.
    fn fetch(&self, ask: &Ask) -> (Reply, String);

    /// The end of the service's log, empty when it has to stay on the box.
    fn log(&self, service: &Service) -> String;

    /// The box's own redactor.
    fn redact(&self, line: &str) -> String;

    /// Runs OpenCode once and gives what it printed, or nothing when the box
    /// could not run it, whatever the model.
    ///
    /// # Errors
    /// The model did not answer.
    fn ask(&self, model: Model, prompt: &str) -> Result<String, Fault>;

    /// A new secret of that many letters and digits.
    fn secret(&self, chars: usize) -> String;

    /// Saves the change, after keeping what was there before.
    ///
    /// # Errors
    /// The settings changed meanwhile, or the box does not take the new ones.
    fn save(&self, service: &Service, proposal: &Proposal) -> Result<(), Fault>;

    /// The whole Compose file the service runs from, with what the Store
    /// adds to it.
    fn settled(&self, service: &Service) -> Option<Value>;

    /// A Compose file as data, nothing when it does not read.
    fn read(&self, text: &str) -> Option<Value>;

    /// Whether the box takes `compose` for this service.
    fn fits(&self, service: &Service, compose: &Value) -> bool;

    /// Runs the service from a project's file, after keeping what was there
    /// before.
    ///
    /// # Errors
    /// As [`Self::save`].
    fn adopt(&self, service: &Service, file: &ProjectFile) -> Result<(), Fault>;

    /// Waits until it is known whether the service works now.
    fn works(&self, kind: Kind, id: &str) -> bool;

    /// Forgets what was there before the change.
    fn forget(&self);

    /// Puts back what was there before the change.
    fn restore(&self);
}
