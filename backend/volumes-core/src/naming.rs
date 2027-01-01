//! One name, one volume, though every box may make one.

use alloc::string::String;
use core::time::Duration;

use anyhow::ensure;

use crate::clock::Clock as _;
use crate::link::Link;
use crate::message::{Message, Reply, Request};
use crate::options::Options;
use crate::placing::{Places, Reach};
use crate::record::Record;

/// Another box is making a volume of the same name right now.
#[derive(Debug, PartialEq, Eq, losos_fields::Fields)]
#[fields(names(said), new)]
pub struct Clash(String);

impl core::fmt::Display for Clash {
    fn fmt(&self, out: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        out.write_str(&self.0)
    }
}

impl core::error::Error for Clash {}

impl<Way: Reach> Places<Way> {
    /// See that there is a volume `full`, which its account calls `name`.
    /// Boxes that make one name at once may all have to take theirs back,
    /// so each tries again after a pause of random length.
    /// # Errors
    /// It is there and unlike `options`, or it cannot be made.
    pub async fn ensure_volume(
        &self,
        name: &str,
        full: &str,
        options: &Options,
    ) -> anyhow::Result<()> {
        for tries_left in (0..6).rev() {
            match self
                .look_or_make(name, full, options, tries_left == 0)
                .await
            {
                Err(error) if tries_left > 0 && error.is::<Clash>() => {
                    tracing::info!("{full}: {error:#}");
                }
                done => return done,
            }
            <Way::Port as Link>::Clock::rest(Self::some_time()?).await;
        }
        Ok(())
    }

    async fn look_or_make(
        &self,
        name: &str,
        full: &str,
        options: &Options,
        last: bool,
    ) -> anyhow::Result<()> {
        let (found, silent) = self.find(full).await?;
        if let Some(there) = found {
            options.suit(name, &there)?;
            // Its maker may be about to take it back. One that still lacks
            // a copy at the last look is an old volume whose box lost it.
            let settled = last || self.is_whole(&there).await;
            ensure!(settled, Clash("another box is still making it".into()));
            return Ok(());
        }
        // Made before with as many copies, one would be on a box that did
        // answer. An empty volume must never stand in for that one.
        ensure!(
            silent.len() < options.copies().unwrap_or(1),
            "{name} may be on a box that does not answer: {}. Switch it on, unpair it, or \
             ask for more copies than there are such boxes",
            silent.join(", ")
        );
        let made = self.claim(full, options).await?;
        tracing::info!("{full}: made, with copies on {}", made.boxes().join(", "));
        Ok(())
    }

    /// Make the volume. Each box looks at the others once its own copies
    /// are there, so of two that make one name at least one sees the other
    /// and takes its own back, which is a [`Clash`].
    async fn claim(&self, full: &str, options: &Options) -> anyhow::Result<Record> {
        let (blocks, copies) = (options.new_blocks(), options.new_copies());
        let made = self.create(full, blocks, copies, options.sealed()).await?;
        let alone = match self.find(full).await {
            Ok((there, _)) => there.is_some_and(|there| *there.id() == *made.id()),
            Err(_) => false,
        };
        if !alone {
            self.drop_copies(&made).await;
        }
        ensure!(
            alone,
            Clash("another box made it at the same moment".into())
        );
        Ok(made)
    }

    /// Whether no box that answers lacks its copy of the volume.
    async fn is_whole(&self, record: &Record) -> bool {
        let asks = record.boxes().iter().map(|at| async {
            let name = record.name().clone();
            let answer = self.link(at).ask_soon(Request::Find { name }).await;
            match answer.map(Message::into_head) {
                Ok(Reply::Found { state }) => {
                    state.is_some_and(|state| *state.record().id() == *record.id())
                }
                _ => true,
            }
        });
        let all = futures_util::future::join_all(asks).await;
        all.into_iter().all(|there| there)
    }

    /// Half a second to three, so boxes that clashed part ways.
    fn some_time() -> anyhow::Result<Duration> {
        let first = Self::fresh_id()?.bytes().take(2).fold(0, |sum, digit| {
            sum * 16 + char::from(digit).to_digit(16).unwrap_or_default()
        });
        Ok(Duration::from_millis(u64::from(500 + first * 10)))
    }
}
