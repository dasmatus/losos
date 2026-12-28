//! The repository the tests start from.

use crate::records::{Repo, Visibility};
use alloc::string::String;

pub(crate) struct Sample;

impl Sample {
    /// A private one with nothing said about it, owned by account 1.
    pub(crate) fn repo(owner: &str, name: &str) -> Repo {
        Repo::build()
            .id(1)
            .owner_id(1)
            .owner(owner.into())
            .name(name.into())
            .description(String::new())
            .private(true)
            .visibility(Visibility::Private)
            .default_branch("main".into())
            .fork_of(None)
            .created(String::new())
            .updated(String::new())
            .chat_room(None)
            .done()
    }
}
