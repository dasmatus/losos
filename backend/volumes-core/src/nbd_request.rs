//! The requests the kernel makes of a volume's disk, and the replies.

use alloc::format;
use alloc::vec::Vec;

use anyhow::{ensure, Context as _};

use crate::block::Size;
use crate::quorum::Lost;

/// A request's first number, and a reply's.
#[derive(Debug, Clone, Copy)]
#[repr(u32)]
enum Magic {
    Request = 0x2560_9513,
    Reply = 0x6744_6698,
}

/// What the kernel asks of the disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Work {
    Read,
    Write,
    Flush,
    Trim,
}

/// The errors a request ends with, as Linux numbers them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Errno {
    Io = 5,
    Invalid = 22,
}

/// One request, read whole.
#[derive(Debug, losos_fields::Fields)]
#[fields(get(forced, cookie, data), copy(work), edit(data))]
pub struct Asked {
    work: Work,
    /// Whether a write must be on the copies before it is answered.
    forced: bool,
    cookie: u64,
    offset: u64,
    len: u32,
    /// A write's bytes, which follow its head.
    data: Vec<u8>,
}

impl Work {
    fn numbered(number: u16) -> Option<Self> {
        match number {
            0 => Some(Self::Read),
            1 => Some(Self::Write),
            3 => Some(Self::Flush),
            4 => Some(Self::Trim),
            _ => None,
        }
    }
}

impl From<Lost> for Errno {
    fn from(_: Lost) -> Self {
        Self::Io
    }
}

impl Asked {
    /// The request whose head is `head`, `None` for NBD's goodbye. A
    /// write's `data` is as long as what follows, for the caller to fill.
    ///
    /// # Errors
    /// It is no request, or a write too long.
    pub fn read(head: &[u8; 28]) -> anyhow::Result<Option<Self>> {
        let (magic, rest) = head.split_first_chunk().context("no magic")?;
        ensure!(
            u32::from_be_bytes(*magic) == Magic::Request as u32,
            "not NBD"
        );
        let (flags, rest) = rest.split_first_chunk().context("no flags")?;
        let (number, rest) = rest.split_first_chunk().context("no number")?;
        let (cookie, rest) = rest.split_first_chunk().context("no cookie")?;
        let (offset, rest) = rest.split_first_chunk().context("no offset")?;
        let len = rest.first_chunk().context("no length")?;
        let (number, len) = (u16::from_be_bytes(*number), u32::from_be_bytes(*len));
        if number == 2 {
            return Ok(None);
        }
        let work = Work::numbered(number).with_context(|| format!("request {number}"))?;
        let mut data = Vec::new();
        if work == Work::Write {
            ensure!(len <= 32 * 1024 * 1024, "a write too long");
            data.resize(usize::try_from(len)?, 0);
        }
        Ok(Some(Self {
            work,
            forced: u16::from_be_bytes(*flags) & 1 == 1,
            cookie: u64::from_be_bytes(*cookie),
            offset: u64::from_be_bytes(*offset),
            len,
            data,
        }))
    }

    /// The blocks it covers on a disk of `bytes`; the kernel was told to
    /// ask for whole ones.
    ///
    /// # Errors
    /// It goes past the end, or covers part of a block.
    pub fn places(&self, bytes: u64) -> Result<Vec<u64>, Errno> {
        let block = Size::Block as u64;
        let end = self.offset.checked_add(u64::from(self.len));
        let end = end.filter(|end| *end <= bytes).ok_or(Errno::Invalid)?;
        if !self.offset.is_multiple_of(block) || !end.is_multiple_of(block) {
            return Err(Errno::Invalid);
        }
        Ok((self.offset / block..end / block).collect())
    }

    /// What a write or a trim leaves in each block of a disk of `bytes`;
    /// a trimmed one is empty.
    ///
    /// # Errors
    /// [`Asked::places`]'.
    pub fn blocks(&self, bytes: u64) -> Result<Vec<(u64, Vec<u8>)>, Errno> {
        let mut whole = self.data.chunks(Size::Block as usize);
        let places = self.places(bytes)?.into_iter();
        let filled = places.map(|index| (index, whole.next().unwrap_or_default().to_vec()));
        Ok(filled.collect())
    }

    /// The bytes of the blocks read, an empty one as its zeros.
    #[must_use]
    pub fn joined(blocks: Vec<Vec<u8>>) -> Vec<u8> {
        let mut out = Vec::with_capacity(blocks.len() * Size::Block as usize);
        for block in blocks {
            let end = out.len() + Size::Block as usize;
            out.extend_from_slice(&block);
            out.resize(end, 0);
        }
        out
    }

    /// The reply to the request with this `cookie`.
    #[must_use]
    pub fn reply(cookie: u64, answer: Result<Vec<u8>, Errno>) -> Vec<u8> {
        let (errno, data) = match answer {
            Ok(data) => (0, data),
            Err(errno) => (errno as u32, Vec::new()),
        };
        let mut out = Vec::with_capacity(16 + data.len());
        out.extend_from_slice(&(Magic::Reply as u32).to_be_bytes());
        out.extend_from_slice(&errno.to_be_bytes());
        out.extend_from_slice(&cookie.to_be_bytes());
        out.extend_from_slice(&data);
        out
    }
}
