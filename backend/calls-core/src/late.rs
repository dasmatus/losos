//! Which waiting packets are not worth reading any more.

use core::time::Duration;

/// A packet that waited for the SFU, told by its first two bytes.
pub struct Late;

impl Late {
    /// A frame that waited longer comes too late to be played.
    #[must_use]
    pub const fn after() -> Duration {
        Duration::from_millis(500)
    }

    /// Whether `packet`, which waited for `waited`, is media nobody can use
    /// now. A box that falls behind catches up by passing these over. The
    /// rest is always read: connection checks, handshakes and reports are
    /// few, and a browser hangs up when its checks go unanswered.
    #[must_use]
    pub fn missed(packet: &[u8], waited: Duration) -> bool {
        waited > Self::after() && Self::is_media(packet)
    }

    /// RTP by its first byte (RFC 7983), and not RTCP by its second
    /// (RFC 5761).
    fn is_media(packet: &[u8]) -> bool {
        matches!(packet, [128..=191, kind, ..] if !(192..=223).contains(kind))
    }
}

#[cfg(test)]
mod tests;
