//! The files the SFU writes its frames to for a test: IVF for video, the
//! container `ffmpeg` and `vpxdec` read, and length-prefixed frames for
//! audio. `backend/src/calls/tap.rs` writes them.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::ids::ParticipantId;

/// How much one tap keeps.
pub struct Caps;

impl Caps {
    /// Frames kept per stream; a test needs seconds, not the whole call.
    #[must_use]
    pub const fn frames_per_stream() -> u32 {
        900
    }

    /// Streams kept in all, so a long test cannot fill the disk.
    #[must_use]
    pub const fn streams() -> usize {
        32
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Audio,
    Video,
}

impl Kind {
    /// The file of `pid`'s stream `mid`: a plain name, whatever `mid` holds.
    #[must_use]
    pub fn file_name(self, pid: ParticipantId, mid: &str) -> String {
        let safe: String = mid.chars().filter(char::is_ascii_alphanumeric).collect();
        match self {
            Kind::Video => format!("video-p{pid}-{safe}.ivf"),
            Kind::Audio => format!("audio-p{pid}-{safe}.bin"),
        }
    }

    /// What a file of this kind starts with. Video has the 32-byte IVF
    /// header: VP8, a 90 kHz clock to match RTP video. The size is a guess;
    /// decoders read it from the frames.
    #[must_use]
    pub fn header(self) -> Vec<u8> {
        let mut head = Vec::new();
        if self == Kind::Audio {
            return head;
        }
        head.extend_from_slice(b"DKIF");
        head.extend_from_slice(&0u16.to_le_bytes()); // version
        head.extend_from_slice(&32u16.to_le_bytes()); // header size
        head.extend_from_slice(b"VP80");
        head.extend_from_slice(&640u16.to_le_bytes());
        head.extend_from_slice(&480u16.to_le_bytes());
        head.extend_from_slice(&90_000u32.to_le_bytes()); // time base denominator
        head.extend_from_slice(&1u32.to_le_bytes()); // numerator
        head.extend_from_slice(&0u32.to_le_bytes()); // frame count, unknown
        head.extend_from_slice(&0u32.to_le_bytes()); // unused
        head
    }

    /// What goes before `frame`: its length, and for video its RTP time.
    #[must_use]
    pub fn before(self, pts: u64, frame: &[u8]) -> Vec<u8> {
        let len = u32::try_from(frame.len()).unwrap_or(u32::MAX);
        let mut front = len.to_le_bytes().to_vec();
        if self == Kind::Video {
            front.extend_from_slice(&pts.to_le_bytes());
        }
        front
    }
}

#[cfg(test)]
mod tests;
