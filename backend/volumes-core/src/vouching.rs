//! Which box's word counts for what: that a volume exists, and that it was
//! deleted.

use alloc::string::String;
use alloc::vec;

use futures_util::future::join_all;

use crate::link::Link as _;
use crate::message::{Message, Reply, Request};
use crate::placing::{Places, Reach};
use crate::record::Record;
use crate::scope::Scope;

impl<Way: Reach> Places<Way> {
    /// Whether what the box `at` says of a volume counts here. One from an
    /// edge gateway's list speaks only for this box's own sealed volumes.
    #[must_use]
    pub fn vouched(&self, record: &Record, at: &String) -> bool {
        let boxes = record.boxes();
        let paired = at == self.me().name() || self.me().peers().contains(at);
        paired || (record.sealed() && boxes.contains(self.me().name()) && boxes.contains(at))
    }

    /// Whether a volume was deleted: a sealed one once the box that made it
    /// says so, and any other once most of its boxes were told to. A box that
    /// merely has no copy, such as one set up anew, proves nothing: the
    /// copy in hand may be the last one.
    pub async fn was_deleted(&self, record: &Record) -> bool {
        let owner = Scope::split(record.name()).map(|(owner, _)| owner);
        let owner = owner.or_else(|| record.sealed().then(|| self.me().name().clone()));
        let voters = owner.map_or_else(|| record.boxes().clone(), |owner| vec![owner]);
        let asks = voters.iter().map(|at| async {
            let id = record.id().clone();
            let answer = self.link(at).ask_soon(Request::Deleted { id }).await;
            matches!(answer.map(Message::into_head), Ok(Reply::Done { .. }))
        });
        let told = join_all(asks).await.into_iter().filter(|told| *told);
        told.count() > voters.len() / 2
    }
}
