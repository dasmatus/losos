//! Making a volume, which picks its boxes, and deleting one.

use alloc::format;
use alloc::string::{String, ToString as _};
use alloc::vec;
use alloc::vec::Vec;

use anyhow::{bail, ensure};
use futures_util::future::join_all;

use crate::link::Link as _;
use crate::message::{Holder, Message, Reply, Request};
use crate::naming::Clash;
use crate::placing::{Places, Reach};
use crate::record::Record;
use crate::state::{About, State};

impl<Way: Reach> Places<Way> {
    /// Make a volume with `copies` copies, on this box and on the paired
    /// boxes that share their storage and have the most room.
    ///
    /// # Errors
    /// Too few boxes can hold one, or one refuses: a [`Clash`] over the name.
    pub async fn create(&self, name: &str, blocks: u64, copies: usize) -> anyhow::Result<Record> {
        let mut boxes = self.choose(copies)?;
        boxes.sort();
        let made = Record::build()
            .name(name.to_string())
            .id(Self::fresh_id()?)
            .blocks(blocks)
            .boxes(boxes)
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

    /// Boxes for `copies` copies, each paired with every other, so any of
    /// them can write the volume when the rest is gone.
    fn choose(&self, copies: usize) -> anyhow::Result<Vec<String>> {
        let mut chosen = vec![self.me()];
        let mut others: Vec<&About> = self
            .others()
            .iter()
            .filter(|about| about.shares())
            .collect();
        others.sort_by_key(|about| (core::cmp::Reverse(about.free()), about.name()));
        for about in others {
            let known = chosen.iter().all(|one| one.paired_with(about));
            if known && chosen.len() < copies {
                chosen.push(about);
            }
        }
        let away = if self.away().is_empty() {
            String::new()
        } else {
            format!("; not answering: {}", self.away().join(", "))
        };
        ensure!(
            chosen.len() == copies,
            "{copies} copies need {copies} boxes that are on, share their storage and are all \
             paired with each other, and only {} can hold one{away}",
            chosen.len()
        );
        Ok(chosen
            .into_iter()
            .map(|about| about.name().clone())
            .collect())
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
