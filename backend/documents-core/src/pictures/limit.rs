//! How much of each thing the picture settings hold.

/// The most of one thing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Limit {
    /// People one person may trust.
    Trusted = 500,
    /// Bytes in the address or chat ID of a trusted entry.
    Address = 255,
    /// Binance orders waiting at once, across the box.
    Orders = 256,
    /// Seconds an order waits. Binance's checkout link lasts minutes, so a
    /// payment not heard of for a month has failed.
    OrderAge = 30 * 24 * 60 * 60,
}

impl Limit {
    #[must_use]
    pub fn size(self) -> usize {
        self as usize
    }

    #[must_use]
    pub fn seconds(self) -> u64 {
        u64::from(self as u32)
    }
}
