//! A failed command's error as the answer the page reads: a typed refusal
//! keeps its words and its status.

mod edge;

use alloc::string::{String, ToString};
use core::fmt::{Debug, Display};

use losos_people_core::account_errors::{AlreadyClaimed, NotReady, Throttled, WrongPassword};

use crate::answer::Answer;

/// A failed command's error, to be answered.
#[derive(losos_fields::Fields)]
#[fields(names(error), new)]
pub struct Refusal<'a>(&'a anyhow::Error);

impl Refusal<'_> {
    /// The first refusal that names this error, else a 500 whose detail goes
    /// to the journal.
    // The client is told only that the command failed: the chain of causes
    // names paths and half the appliance's layout.
    #[must_use]
    pub fn answer(&self) -> Answer {
        if let Some(answer) = self
            .typed()
            .or_else(|| self.plain())
            .or_else(|| self.waits())
            .or_else(|| self.edge())
        {
            return answer;
        }
        // A second owner, or the first one again after the grace window:
        // the sentence, as a 409 the wizard already knows how to show.
        if let Some(why) = self.sentence::<AlreadyClaimed>() {
            tracing::warn!("claim refused: the box already has an owner");
            return Answer::said(409, why);
        }
        tracing::error!(error = ?self.0, "admin API command failed");
        Answer::said(500, "command failed; see the lososd journal")
    }

    /// The error as a `Kind`, when it is one.
    fn known<Kind: Display + Debug + Send + Sync + 'static>(&self) -> Option<&Kind> {
        self.0.downcast_ref::<Kind>()
    }

    /// The sentence of an error of this kind.
    fn sentence<Kind: Display + Debug + Send + Sync + 'static>(&self) -> Option<String> {
        self.known::<Kind>().map(ToString::to_string)
    }

    /// The refusals that carry a status of their own, and the store's.
    fn typed(&self) -> Option<Answer> {
        // A change to the people the Users pane cannot make: who and why.
        if let Some(refused) = self.known::<losos_people_core::refused::Refused>() {
            return Some(Answer::said(refused.status(), refused.to_string()));
        }
        if let Some(refused) = self.known::<losos_owner_core::schizo::Refused>() {
            return Some(Answer::said(refused.status(), refused.to_string()));
        }
        if let Some(refused) = self.known::<losos_chat_core::moderation::Refused>() {
            return Some(Answer::said(refused.status(), refused.message()));
        }
        // A market answer the owner can act on keeps its words; it is the
        // registrar's own sentence, vetted by `losos_market_core`.
        if let Some(refused) = self.known::<losos_market_core::Refused>() {
            return Some(Answer::said(refused.status(), refused.message()));
        }
        // Store requests the caller can fix, and ids and tokens that are not
        // here.
        self.sentence::<losos_store_core::Forbidden>()
            .map(|why| Answer::said(403, why))
            .or_else(|| {
                self.sentence::<losos_store_core::Invalid>()
                    .map(|why| Answer::said(400, why))
            })
            .or_else(|| {
                self.sentence::<losos_store_core::Missing>()
                    .map(|why| Answer::said(404, why))
            })
    }

    /// Sentences the owner can act on: 400 for a request to change, 409 for
    /// what cannot happen right now.
    fn plain(&self) -> Option<Answer> {
        self.sentence::<losos_state_core::options::Rejected>()
            .or_else(|| self.sentence::<losos_apps_core::apps::Invalid>())
            .or_else(|| self.sentence::<losos_state_core::add_disk::Invalid>())
            .or_else(|| self.sentence::<losos_documents_core::pins::Invalid>())
            .or_else(|| self.sentence::<losos_documents_core::user_apps::Invalid>())
            .or_else(|| self.sentence::<losos_people_core::refused::BadDetails>())
            .map(|why| Answer::said(400, why))
            .or_else(|| {
                self.sentence::<losos_apps_core::apps::Conflict>()
                    .or_else(|| self.sentence::<losos_state_core::backup::Busy>())
                    .map(|why| Answer::said(409, why))
            })
    }

    /// Not now: something still starting, or a sign-in to wait out.
    fn waits(&self) -> Option<Answer> {
        // Something the request needs is still starting (LosOS Cloud, LosOS
        // Repos): 503 with the reason and a Retry-After, so the page waits
        // and says why.
        if let Some(refused) = self.known::<NotReady>() {
            let why = refused.why();
            tracing::info!(reason = why.as_str(), "refused: not ready yet");
            return Some(
                Answer::said(503, why.as_str())
                    .with("ready", false)
                    .with("waitingFor", why.as_str())
                    .after(10),
            );
        }
        // 401, which the dialog shows as "try again" and the caller counts
        // as a failure for the per-address throttle, like a wrong token.
        if let Some(why) = self.sentence::<WrongPassword>() {
            tracing::info!("sign-in refused: wrong password");
            return Some(Answer::said(401, why));
        }
        // Too many wrong passwords from this address; the page says "wait"
        // rather than "wrong".
        let why = self.sentence::<Throttled>()?;
        tracing::warn!("password refused: this address is waiting out its wrong guesses");
        Some(Answer::said(429, why).after(30))
    }
}
