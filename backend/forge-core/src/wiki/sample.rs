//! The repository whose wiki the tests read.

use crate::records::{Repo, Visibility};
use alloc::string::String;

pub(super) struct Sample;

impl Sample {
    pub(super) fn repo() -> Repo {
        Repo::build()
            .id(1)
            .owner_id(1)
            .owner("Eva".into())
            .name("Garden".into())
            .description("Beds".into())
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
