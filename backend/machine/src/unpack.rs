//! Unpacking an image that came packed ([`Packing`]).

use std::io::Read as _;

use anyhow::Context as _;
use losos_machine_core::{Packing, Paths};

use crate::program::Run;

/// The downloaded image, packed or not.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(crate) struct Unpack<'a> {
    paths: &'a Paths,
    /// The most bytes it may have unpacked.
    room: u64,
}

impl Unpack<'_> {
    /// Tell how it is packed from its first bytes.
    ///
    /// # Errors
    /// The file cannot be read.
    pub(crate) fn packing(&self) -> anyhow::Result<Packing> {
        let file = self.paths.fetched();
        let mut head = Vec::new();
        std::fs::File::open(&file)
            .and_then(|open| open.take(6).read_to_end(&mut head))
            .with_context(|| format!("reading {file}"))?;
        Ok(Packing::of(&head))
    }

    /// Unpack it in its own place, as the guest's user, into at most
    /// `room` bytes: a few packed ones can stand for any number.
    ///
    /// # Errors
    /// The file is damaged or too large, or the volume is full.
    pub(crate) async fn undo(&self, packing: Packing) -> anyhow::Result<()> {
        let Some(program) = packing.program() else {
            return Ok(());
        };
        let (file, plain) = (self.paths.fetched(), self.paths.unpacked());
        let mut command = Run::new(program).as_guest();
        command.stdin(std::fs::File::open(&file)?);
        Run::into_file(command, plain.as_ref(), self.room).await?;
        std::fs::rename(&plain, &file).context("keeping the unpacked image")
    }
}
