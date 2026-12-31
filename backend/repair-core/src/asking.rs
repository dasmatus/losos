//! Asking one model after another until one gives a usable answer.

use alloc::vec::Vec;

use losos_states::State;

use super::repair::End;
use super::{
    Answer, Events, Hands, Heard, LogLines, Model, Pause, Prompt, Proposal, Repair, Service, Shown,
};

/// How often one attempt asks again after an answer it cannot use.
#[derive(Debug, Clone, Copy)]
enum Most {
    Answers = 3,
}

impl<H: Hands> Repair<'_, H> {
    /// The first answer that can be used, from one model after another.
    pub(crate) fn answer(
        &self,
        service: &Service,
        shown: &Shown,
    ) -> Result<(Answer, Option<Proposal>), End> {
        let redact = |line: &str| self.hands().redact(line);
        let reason = LogLines::new(service.reason()).line(shown.veil(), &redact);
        let log = LogLines::new(&self.hands().log(service)).cleaned(shown.veil(), &redact);
        let prompt = Prompt::build()
            .kind(service.kind())
            .shown(shown)
            .reason(&reason)
            .log(&log)
            .lang(&self.hands().book(|book| book.lang().clone()))
            .done()
            .text();
        let mut unusable = 0;
        while unusable < Most::Answers as usize {
            let model = self.model()?;
            let printed = self
                .hands()
                .ask(model, &prompt)
                .map_err(|_| End::new(State::Failed, "notStarted"))?;
            match Events::new(&printed).heard() {
                Heard::Limited(until) => self.rest(model, true, until),
                Heard::Silent => self.rest(model, false, None),
                Heard::Forbidden(_) => unusable += 1,
                Heard::Text(text) => match self.read(service, shown, &text) {
                    Some(answer) => return Ok(answer),
                    None => unusable += 1,
                },
            }
        }
        Err(End::new(State::Refused, "notFollowed"))
    }

    /// The model whose turn it is, written down as asked.
    fn model(&self) -> Result<Model, End> {
        let now = self.hands().now();
        let next = self
            .hands()
            .book(|book| match (book.paused(now), book.rests().next(now)) {
                (None, Some(model)) => {
                    book.asked(now);
                    Ok(model)
                }
                (pause, _) => Err(pause.map_or("modelLimit", Pause::code)),
            });
        let model = next.map_err(|code| End::new(State::Waiting, code))?;
        self.note(|attempt| attempt.set_model(model.id().into()));
        Ok(model)
    }

    fn rest(&self, model: Model, is_limit: bool, until: Option<u64>) {
        let now = self.hands().now();
        self.hands().book(|book| {
            if is_limit {
                let wait = until.map(|until| until.saturating_sub(now));
                book.rests_mut().limited(model, now, wait);
            } else {
                book.rests_mut().silent(model, now);
            }
        });
    }

    /// An answer with no changes says what a person has to do.
    fn read(
        &self,
        service: &Service,
        shown: &Shown,
        text: &str,
    ) -> Option<(Answer, Option<Proposal>)> {
        let answer = Answer::parse(text).ok()?;
        if answer.changes().is_empty() {
            return Some((answer, None));
        }
        let changes: &Vec<_> = answer.changes();
        let mut draw = |chars: usize| self.hands().secret(chars);
        let proposal =
            Proposal::check(service.kind(), service.compose(), shown, changes, &mut draw).ok()?;
        Some((answer, Some(proposal)))
    }
}
