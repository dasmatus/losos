//! One attempt from start to end.

use alloc::string::String;
use alloc::vec::Vec;

use losos_states::State;
use serde_json::Value;

use super::{Attempt, Fault, Hands, Images, Kept, Kind, Probe, Service, Shown};

/// How an attempt ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct End {
    state: State,
    code: &'static str,
    image: Option<String>,
}

impl End {
    pub(crate) fn new(state: State, code: &'static str) -> Self {
        Self {
            state,
            code,
            image: None,
        }
    }
}

impl From<Kept> for End {
    fn from(kept: Kept) -> Self {
        Self {
            state: State::Refused,
            code: kept.code(),
            image: kept.image().map(String::from),
        }
    }
}

/// The repairs, done by `hands`.
#[derive(losos_fields::Fields)]
#[fields(new, names(hands), copy(hands))]
pub struct Repair<'a, H>(&'a H);

impl<H: Hands> Repair<'_, H> {
    /// Tries to repair one service, and writes down how it went. Says whether
    /// the models are next, once the service has its old settings again.
    #[must_use]
    pub fn run(&self, kind: Kind, id: &str, by_hand: bool) -> bool {
        let Some(service) = self.0.service(kind, id) else {
            return false;
        };
        let now = self.0.now();
        let attempt = Attempt::new(kind, id, service.name(), now, by_hand);
        let attempt = attempt.marked(service.mark().clone());
        self.0.book(|book| book.begin(attempt));
        let end = self.steps(&service).unwrap_or_else(|end| end);
        self.end(&end);
        self.0
            .book(|book| book.last(kind, id).is_some_and(Attempt::is_for_models))
    }

    /// Takes up a change that was being tried when the box stopped.
    pub fn resume(&self, kind: Kind, id: &str) {
        let end = self.outcome(kind, id);
        self.end(&end);
    }

    /// Ends an attempt the box stopped in before anything was changed.
    pub fn interrupted(&self) {
        self.note(|attempt| {
            if attempt.state() == State::Running {
                attempt.end(State::Failed, "interrupted", None);
            }
        });
    }

    fn end(&self, end: &End) {
        self.note(|attempt| attempt.end(end.state, end.code, end.image.as_deref()));
    }

    pub(crate) fn note(&self, write: impl FnOnce(&mut Attempt)) {
        self.0.book(|book| book.latest_mut().map(write));
    }

    fn steps(&self, service: &Service) -> Result<End, End> {
        // Nothing of the service leaves the box before this has passed.
        self.is_public(service.compose())?;
        if let Some(end) = self.project(service) {
            return Ok(end);
        }
        let now = self.0.now();
        let paused = self
            .0
            .book(|book| book.paused_for(service.kind(), service.id(), now));
        if let Some(pause) = paused {
            return Err(End::new(State::Waiting, pause.code()));
        }
        let shown = Shown::of(
            service.kind(),
            service.compose(),
            &[service.id(), service.name()],
        );
        let (answer, proposal) = self.answer(service, &shown)?;
        self.note(|attempt| {
            attempt.set_cause(answer.told(shown.veil()));
            attempt.set_sources(answer.links());
            attempt.set_changes(
                proposal
                    .as_ref()
                    .map_or_else(Vec::new, |proposal| proposal.told().clone()),
            );
        });
        let Some(proposal) = proposal else {
            return Ok(End::new(State::Skipped, "byHand"));
        };
        self.0
            .save(service, &proposal)
            .map_err(|Fault| End::new(State::Failed, "notSaved"))?;
        Ok(self.outcome(service.kind(), service.id()))
    }

    /// Waits for the service, and puts the old settings back if it does not
    /// work. Without a model it was the project's own file that was tried.
    pub(crate) fn outcome(&self, kind: Kind, id: &str) -> End {
        let works = self.0.works(kind, id);
        if works {
            self.0.forget();
        } else {
            self.0.restore();
        }
        let asked = self
            .0
            .book(|book| book.last(kind, id).is_some_and(Attempt::asked));
        match (asked, works) {
            (false, _) => Self::tried(works),
            (true, true) => End::new(State::Done, "repaired"),
            (true, false) => End::new(State::Failed, "noHelp"),
        }
    }

    /// Every image is proven public, asked of its registry with no account.
    pub(crate) fn is_public(&self, compose: &Value) -> Result<(), Kept> {
        for image in Images::of(compose)? {
            let probe = Probe::of(&image);
            let (first, _) = self.0.fetch(&probe.first());
            let Some(everyone) = probe.token(&first)? else {
                continue;
            };
            let (_, body) = self.0.fetch(&everyone);
            let token = Probe::token_in(&body);
            let (last, _) = self.0.fetch(&probe.again(&token)?);
            probe.verdict(&last)?;
        }
        Ok(())
    }
}
