//! The opening of the NBD protocol (fixed newstyle), as `nbd-client`
//! speaks it before the kernel takes the socket over.

use alloc::vec;
use alloc::vec::Vec;

use anyhow::{ensure, Context as _};

use crate::block::Size;

/// The numbers both sides open with.
#[derive(Debug, Clone, Copy)]
#[repr(u64)]
enum Magic {
    Server = 0x4e42_444d_4147_4943,
    Option = 0x4948_4156_454f_5054,
    Reply = 0x0003_e889_0455_65a9,
}

/// What the client asks for, one option at a time.
#[derive(Debug, Clone, Copy)]
#[repr(u32)]
enum Ask {
    ExportName = 1,
    Abort = 2,
    Info = 6,
    Go = 7,
}

/// What an option is answered with.
#[derive(Debug, Clone, Copy)]
#[repr(u32)]
enum Answer {
    Ack = 1,
    Info = 3,
    Unsupported = 0x8000_0001,
}

/// Flags of the disk: it has flags, flush, forced writes and trim.
#[derive(Debug, Clone, Copy)]
#[repr(u16)]
enum Can {
    Flags = 1,
    Flush = 1 << 2,
    ForcedWrite = 1 << 3,
    Trim = 1 << 5,
}

/// The disk as the client is told of it.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub struct Export {
    bytes: u64,
}

/// What happens once an option is answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Next {
    /// The client asks for another option.
    Option,
    /// The client has the disk; requests follow.
    Requests,
    /// The client leaves.
    Nothing,
}

impl Export {
    fn flags() -> u16 {
        Can::Flags as u16 | Can::Flush as u16 | Can::ForcedWrite as u16 | Can::Trim as u16
    }

    /// What the server says first.
    #[must_use]
    pub fn greeting() -> Vec<u8> {
        let mut out = (Magic::Server as u64).to_be_bytes().to_vec();
        out.extend_from_slice(&(Magic::Option as u64).to_be_bytes());
        // Fixed newstyle, and no run of zeros after the export's flags.
        out.extend_from_slice(&0b11_u16.to_be_bytes());
        out
    }

    /// The option a client asks for and how many bytes follow its head.
    ///
    /// # Errors
    /// It is no option, or too long.
    pub fn option(head: &[u8; 16]) -> anyhow::Result<(u32, usize)> {
        let (magic, rest) = head.split_first_chunk().context("no magic")?;
        ensure!(
            u64::from_be_bytes(*magic) == Magic::Option as u64,
            "not NBD"
        );
        let (option, rest) = rest.split_first_chunk().context("no option")?;
        let len = u32::from_be_bytes(*rest.first_chunk().context("no length")?);
        ensure!(len <= 4096, "an option too long");
        Ok((u32::from_be_bytes(*option), usize::try_from(len)?))
    }

    /// The answer to `option` for a client whose flags are `client`.
    ///
    /// # Errors
    /// Never in practice: every length here is small.
    pub fn answer(self, client: u32, option: u32) -> anyhow::Result<(Vec<u8>, Next)> {
        if option == Ask::ExportName as u32 {
            let mut out = self.bytes.to_be_bytes().to_vec();
            out.extend_from_slice(&Self::flags().to_be_bytes());
            if client & 2 == 0 {
                out.extend_from_slice(&[0; 124]);
            }
            return Ok((out, Next::Requests));
        }
        if option == Ask::Go as u32 {
            return Ok((self.describe(option)?, Next::Requests));
        }
        if option == Ask::Info as u32 {
            return Ok((self.describe(option)?, Next::Option));
        }
        if option == Ask::Abort as u32 {
            return Ok((Self::reply(option, Answer::Ack, &[])?, Next::Nothing));
        }
        Ok((Self::reply(option, Answer::Unsupported, &[])?, Next::Option))
    }

    fn describe(self, option: u32) -> anyhow::Result<Vec<u8>> {
        // Kind 0: the size and flags. Kind 3: the block sizes, smallest,
        // preferred and largest.
        let mut export = vec![0, 0];
        export.extend_from_slice(&self.bytes.to_be_bytes());
        export.extend_from_slice(&Self::flags().to_be_bytes());
        let mut out = Self::reply(option, Answer::Info, &export)?;
        let block = u32::try_from(Size::Block as usize)?;
        let mut sizes = vec![0, 3];
        for size in [block, block, u32::try_from(Size::Batch as usize)?] {
            sizes.extend_from_slice(&size.to_be_bytes());
        }
        out.extend(Self::reply(option, Answer::Info, &sizes)?);
        out.extend(Self::reply(option, Answer::Ack, &[])?);
        Ok(out)
    }

    fn reply(option: u32, answer: Answer, data: &[u8]) -> anyhow::Result<Vec<u8>> {
        let mut out = (Magic::Reply as u64).to_be_bytes().to_vec();
        for word in [option, answer as u32, u32::try_from(data.len())?] {
            out.extend_from_slice(&word.to_be_bytes());
        }
        out.extend_from_slice(data);
        Ok(out)
    }
}
