//! Making a volume, which picks its boxes, and deleting one.

use alloc::format;
use alloc::string::{String, ToString as _};
use alloc::vec::Vec;

use anyhow::{bail, ensure};
use futures_util::future::join_all;

use crate::link::Link as _;
use crate::message::{Holder, Message, Reply, Request};
use crate::naming::Clash;
use crate::placing::{Places, Reach};
use crate::record::Record;
use crate::state::State;

impl<Way: Reach> Places<Way> {
    /// Make a volume with `copies` copies, here and on the boxes with the most
    /// room ([`Places::choose`]).
    ///
    /// # Errors
    /// Too few boxes can hold one, or one refuses: a [`Clash`] over the name.
    pub async fn create(
        &self,
        name: &str,
        blocks: u64,
        copies: usize,
        sealed: bool,
    ) -> anyhow::Result<Record> {
        let mut boxes = self.choose(copies, sealed)?;
        boxes.sort();
        let made = Record::build()
            .name(name.to_string())
            .id(Self::fresh_id()?)
            .blocks(blocks)
            .boxes(boxes)
            .sealed(sealed)
            .done();
        let record = &made;
        let asks = record.boxes().iter().map(|at| async move {
            let create = Request::Create {
                record: record.clone(),
            };
            match self.link(at).ask_soon(create).await.map(Message::into_head) {
                Ok(Reply::Done { .. }) => None,
                Ok(Reply::Taken) => Some((true, format!("{at}: another volume has this name"))),
                Ok(Reply::Refused { why }) => Some((false, format!("{at}: {why}"))),
                other => Some((false, format!("{at}: {other:?}"))),
            }
        });
        let refused: Vec<(bool, String)> = join_all(asks).await.into_iter().flatten().collect();
        if refused.is_empty() {
            return Ok(made);
        }
        self.drop_copies(record).await;
        let clash = refused.iter().any(|(taken, _)| *taken);
        let why: Vec<String> = refused.into_iter().map(|(_, why)| why).collect();
        let why = format!("not every copy could be made: {}", why.join("; "));
        ensure!(!clash, Clash::new(why));
        bail!(why)
    }

    /// A new volume's id: random, in hex.
    ///
    /// # Errors
    /// The system has no random bytes to give.
    pub fn fresh_id() -> anyhow::Result<String> {
        Ok(format!("{:032x}", u128::from_be_bytes(Way::random()?)))
    }

    /// Delete the volume. A box that is off drops its copy by itself once
    /// it is back ([`Places::tidy`]).
    ///
    /// # Errors
    /// A box has it mounted, or too few boxes are in reach to be sure.
    pub async fn remove(&self, record: &Record) -> anyhow::Result<()> {
        if record.sealed() {
            return self.remove_own(record).await;
        }
        let asks = record
            .boxes()
            .iter()
            .map(|at| self.state(at, record.name()));
        let states: Vec<Option<State>> = join_all(asks).await.into_iter().flatten().collect();
        ensure!(
            states.len() >= record.majority(),
            "{} of its {} boxes answer",
            states.len(),
            record.boxes().len()
        );
        let writers = states
            .into_iter()
            .flatten()
            .filter_map(|state| state.writer().clone());
        if let Some(writer) = writers
            .into_iter()
            .find(|writer| *writer != *self.me().name())
        {
            bail!("{writer} has it mounted");
        }
        let answers = self.drop_copies(record).await;
        let gone = answers.iter().filter(|answer| answer.is_ok()).count();
        let mut left = Vec::new();
        for error in answers.iter().filter_map(|answer| answer.as_ref().err()) {
            tracing::info!("{}: a copy is left for later: {error:#}", record.name());
            left.push(format!("{error:#}"));
        }
        let left = left.join("; ");
        ensure!(
            gone >= record.majority(),
            "{gone} copies were deleted: {left}"
        );
        Ok(())
    }

    /// Delete a volume only this box can read. Its own word is enough: the
    /// other boxes drop their copies now, or once they hear it from here.
    async fn remove_own(&self, record: &Record) -> anyhow::Result<()> {
        for told in self.drop_on(record, [self.me().name()]).await {
            told?;
        }
        let others = record.boxes().iter().filter(|at| *at != self.me().name());
        for error in self
            .drop_on(record, others)
            .await
            .iter()
            .filter_map(|told| told.as_ref().err())
        {
            tracing::info!("{}: a copy is left for later: {error:#}", record.name());
        }
        Ok(())
    }

    pub async fn drop_copies(&self, record: &Record) -> Vec<anyhow::Result<()>> {
        self.drop_on(record, record.boxes()).await
    }

    /// Have the boxes `at` delete their copies of a volume.
    pub async fn drop_on<'a>(
        &self,
        record: &Record,
        at: impl IntoIterator<Item = &'a String>,
    ) -> Vec<anyhow::Result<()>> {
        let asks = at.into_iter().map(|at| async move {
            let volume = Holder::build()
                .name(record.name().clone())
                .id(record.id().clone())
                .writer(self.me().name().clone())
                .epoch(0)
                .done();
            match self
                .link(at)
                .ask_soon(Request::Remove { volume })
                .await?
                .head()
            {
                Reply::Done { .. } | Reply::Missing => Ok(()),
                Reply::Refused { why } => bail!("{at}: {why}"),
                other => bail!("{at}: {other:?}"),
            }
        });
        join_all(asks).await
    }
}
