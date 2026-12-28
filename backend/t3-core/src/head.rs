//! The five bytes ahead of every frame's body.

use crate::{Broken, Frame, Limit};

/// The kind of a frame and how long its body is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Head {
    kind: u8,
    length: usize,
}

impl Head {
    /// Read the five bytes.
    ///
    /// # Errors
    /// The body would be over the limit.
    pub fn read(head: [u8; 5]) -> Result<Self, Broken> {
        let [one, two, three, four, kind] = head;
        let length = usize::try_from(u32::from_be_bytes([one, two, three, four]))
            .map_err(|_| Broken::TooLong)?;
        if length > Limit::Frame.bytes() {
            return Err(Broken::TooLong);
        }
        Ok(Self { kind, length })
    }

    /// How many bytes follow.
    #[must_use]
    pub fn length(self) -> usize {
        self.length
    }

    /// The frame with this body.
    ///
    /// # Errors
    /// The kind is unknown, or the body does not read.
    pub fn frame(self, body: &[u8]) -> Result<Frame, Broken> {
        Frame::unpack(self.kind, body)
    }
}
