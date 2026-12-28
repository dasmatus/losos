//! A review somebody asked for.

use super::super::super::server::State;
use losos_forge_core::reviewer::queue::Bot;
use losos_forge_core::reviewer::queue::Reason;

/// A review somebody asked for.
pub struct Asked;

impl Asked {
    /// Someone asked a reviewer for a review; the reviewer answers when it is
    /// the one asked.
    pub fn review_requested(state: &State, repo_id: i64, issue_id: i64, head: &str, user_id: i64) {
        let result = (|| -> anyhow::Result<()> {
            let bot = state.store().ensure_bot(Bot::login(), Bot::name())?;
            if user_id != bot.id()
                || !state.reviewer().review_on()
                || !state.store().ai_review(repo_id)?
            {
                return Ok(());
            }
            state
                .store()
                .queue_review(repo_id, issue_id, head, None, Reason::Requested)?;
            state.reviewer().wake();
            Ok(())
        })();
        if let Err(e) = result {
            tracing::warn!(error = ?e, "the reviewer could not take a review request");
        }
    }
}
