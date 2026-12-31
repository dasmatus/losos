//! A box that is only pretended.

use alloc::string::String;
use alloc::vec::Vec;
use core::cell::{Cell, RefCell};

use losos_states::State;
use serde_json::json;

use crate::{Ask, Book, Fault, Hands, Kind, Model, Proposal, Repair, Reply, Service};

/// A box with one service, whose image is `image`.
#[derive(losos_fields::Fields)]
#[fields(get(book, did, answers, now), set(registry, works, is_stuck))]
pub(super) struct Pretend {
    image: &'static str,
    registry: u16,
    answers: RefCell<Vec<String>>,
    works: bool,
    is_stuck: bool,
    book: RefCell<Book>,
    prompts: RefCell<Vec<(Model, String)>>,
    did: RefCell<Vec<&'static str>>,
    now: Cell<u64>,
}

impl Pretend {
    pub(super) fn new(image: &'static str, answers: &[String]) -> Self {
        Self {
            image,
            registry: 200,
            answers: RefCell::new(answers.iter().rev().cloned().collect()),
            works: true,
            is_stuck: false,
            book: RefCell::default(),
            prompts: RefCell::default(),
            did: RefCell::default(),
            now: Cell::new(1000),
        }
    }

    pub(super) fn run(&self) -> (State, String) {
        Repair::new(self).run(Kind::App, "wiki", true);
        let book = self.book.borrow();
        let last = book.last(Kind::App, "wiki").unwrap();
        (last.state(), last.code().clone())
    }

    pub(super) fn asked(&self) -> Vec<Model> {
        self.prompts
            .borrow()
            .iter()
            .map(|(model, _)| *model)
            .collect()
    }
}

impl Hands for Pretend {
    fn now(&self) -> u64 {
        self.now.get()
    }

    fn book<T>(&self, with: impl FnOnce(&mut Book) -> T) -> T {
        with(&mut self.book.borrow_mut())
    }

    fn service(&self, kind: Kind, id: &str) -> Option<Service> {
        let compose = json!({ "services": { "web": {
            "image": self.image, "environment": { "MODE": "nonsense" } } } });
        let service = Service::build()
            .kind(kind)
            .id(id.into())
            .name("Wiki".into());
        Some(
            service
                .reason("MODE is invalid".into())
                .compose(compose)
                .mark("one".into())
                .done(),
        )
    }

    fn fetch(&self, _: &Ask) -> (Reply, String) {
        self.did.borrow_mut().push("fetch");
        (Reply::new(self.registry, String::new()), String::new())
    }

    fn log(&self, _: &Service) -> String {
        "error: MODE is invalid".into()
    }

    fn redact(&self, line: &str) -> String {
        line.into()
    }

    fn ask(&self, model: Model, prompt: &str) -> Result<String, Fault> {
        self.prompts.borrow_mut().push((model, prompt.into()));
        if self.is_stuck {
            return Err(Fault);
        }
        Ok(self.answers.borrow_mut().pop().unwrap_or_default())
    }

    fn secret(&self, chars: usize) -> String {
        "s".repeat(chars)
    }

    fn save(&self, _: &Service, proposal: &Proposal) -> Result<(), Fault> {
        assert_eq!(proposal.edits().len(), 1);
        self.did.borrow_mut().push("save");
        Ok(())
    }

    fn works(&self, _: Kind, _: &str) -> bool {
        self.works
    }

    fn forget(&self) {
        self.did.borrow_mut().push("forget");
    }

    fn restore(&self) {
        self.did.borrow_mut().push("restore");
    }
}
