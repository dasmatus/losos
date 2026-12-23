//! The opening of the NBD protocol (fixed newstyle), as `nbd-client`
//! speaks it before the kernel takes the socket over.

use anyhow::{bail, ensure};
use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _};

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
#[derive(Debug, Clone, Copy)]
pub struct Export {
    pub bytes: u64,
}

impl Export {
    fn flags() -> u16 {
        Can::Flags as u16 | Can::Flush as u16 | Can::ForcedWrite as u16 | Can::Trim as u16
    }

    /// Greet a client and tell it the disk; requests follow.
    ///
    /// # Errors
    /// The client leaves or speaks something else.
    pub async fn greet<S: AsyncRead + AsyncWrite + Unpin>(
        self,
        wire: &mut S,
    ) -> anyhow::Result<()> {
        wire.write_u64(Magic::Server as u64).await?;
        wire.write_u64(Magic::Option as u64).await?;
        // Fixed newstyle, and no run of zeros after the export's flags.
        wire.write_u16(0b11).await?;
        wire.flush().await?;
        let client = wire.read_u32().await?;
        loop {
            ensure!(wire.read_u64().await? == Magic::Option as u64, "not NBD");
            let option = wire.read_u32().await?;
            let len = wire.read_u32().await?;
            ensure!(len <= 4096, "an option too long");
            let mut data = vec![0; usize::try_from(len)?];
            wire.read_exact(&mut data).await?;
            if option == Ask::ExportName as u32 {
                wire.write_u64(self.bytes).await?;
                wire.write_u16(Self::flags()).await?;
                if client & 2 == 0 {
                    wire.write_all(&[0; 124]).await?;
                }
                return Ok(wire.flush().await?);
            }
            if option == Ask::Go as u32 || option == Ask::Info as u32 {
                self.describe(wire, option).await?;
                if option == Ask::Go as u32 {
                    return Ok(());
                }
            } else if option == Ask::Abort as u32 {
                Self::reply(wire, option, Answer::Ack, &[]).await?;
                bail!("the client left");
            } else {
                Self::reply(wire, option, Answer::Unsupported, &[]).await?;
            }
        }
    }

    async fn describe<S: AsyncWrite + Unpin>(
        self,
        wire: &mut S,
        option: u32,
    ) -> anyhow::Result<()> {
        // Kind 0: the size and flags. Kind 3: the block sizes, smallest,
        // preferred and largest.
        let mut export = vec![0, 0];
        export.extend_from_slice(&self.bytes.to_be_bytes());
        export.extend_from_slice(&Self::flags().to_be_bytes());
        Self::reply(wire, option, Answer::Info, &export).await?;
        let block = u32::try_from(Size::Block as usize)?;
        let mut sizes = vec![0, 3];
        for size in [block, block, u32::try_from(Size::Batch as usize)?] {
            sizes.extend_from_slice(&size.to_be_bytes());
        }
        Self::reply(wire, option, Answer::Info, &sizes).await?;
        Self::reply(wire, option, Answer::Ack, &[]).await
    }

    async fn reply<S: AsyncWrite + Unpin>(
        wire: &mut S,
        option: u32,
        answer: Answer,
        data: &[u8],
    ) -> anyhow::Result<()> {
        wire.write_u64(Magic::Reply as u64).await?;
        wire.write_u32(option).await?;
        wire.write_u32(answer as u32).await?;
        wire.write_u32(u32::try_from(data.len())?).await?;
        wire.write_all(data).await?;
        Ok(wire.flush().await?)
    }
}
