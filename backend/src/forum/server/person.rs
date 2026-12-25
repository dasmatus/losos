use super::{Api, Caller, Forum, Given, Reply};

/// What one person wrote, for the card their name opens.
pub(super) struct PersonActivity;

impl PersonActivity {
    /// Their newest topics, replies, channel messages and blog articles, for
    /// someone signed in.
    pub(super) fn written(forum: &Forum, caller: &Caller, given: &Given<'_>) -> Reply {
        caller.signed_in()?;
        Api::made(forum.store.written_by(&given.path("name"))?)
    }
}
