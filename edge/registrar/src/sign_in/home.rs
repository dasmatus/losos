//! A box that can vouch for a person (`server::manage::through_box`): where
//! its LosOS Login is, and the token its approvals are signed with.

use std::fmt;
use std::sync::PoisonError;

use super::SignIn;

/// One box, as its last heartbeat named it.
#[derive(Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Home {
    /// Its name on the local network, without `.local`.
    lan: String,
    /// The box's token on this edge.
    secret: String,
}

impl fmt::Debug for Home {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("Home")
            .field("lan", &self.lan)
            .finish_non_exhaustive()
    }
}

impl SignIn {
    /// The box `id`, when it takes part and said so in its last heartbeat.
    #[must_use]
    pub fn home(&self, id: &str) -> Option<Home> {
        let boxes = self.boxes.lock().unwrap_or_else(PoisonError::into_inner);
        let known = boxes.get(id)?;
        Some(Home {
            lan: known.lan.clone(),
            secret: known.token.clone(),
        })
    }
}
