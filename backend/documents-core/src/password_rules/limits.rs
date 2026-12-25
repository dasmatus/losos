//! How large a rule may be, so one saved set stays cheap to check.

use alloc::{format, string::String};

/// The largest of each thing a rule holds.
#[derive(Debug, Clone, Copy)]
#[repr(u16)]
pub(super) enum Limit {
    /// Rules on one box.
    Rules = 30,
    /// Words in one rule.
    Words = 50,
    /// Characters a rule may ask for.
    Characters = 128,
    /// Characters in a rule's own words.
    LabelChars = 160,
    /// Characters in a pattern.
    PatternChars = 200,
    /// A sum or a product.
    Total = 9999,
}

impl Limit {
    pub(super) fn size(self) -> usize {
        usize::from(self as u16)
    }

    /// `value` as a rule may ask for it: from 1 up to this limit.
    pub(super) fn holds(self, value: u32, what: &str) -> Result<(), String> {
        let most = self as u16;
        if (1..=u32::from(most)).contains(&value) {
            Ok(())
        } else {
            Err(format!("{what} is a number from 1 to {most}"))
        }
    }
}
