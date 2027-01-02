//! The countdown before the installer erases the disks, and the screen after
//! somebody cancelled it.

use super::{Product, Row};
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};
use core::time::Duration;

/// The wait before the disks in it are erased. It needs no answer.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(with(product))]
pub struct Countdown {
    drives: Vec<String>,
    product: Product,
}

impl Countdown {
    /// A countdown before erasing `drives`.
    #[must_use]
    pub fn new(drives: Vec<String>) -> Self {
        Self {
            drives,
            product: Product::Box,
        }
    }

    /// How long it waits.
    #[must_use]
    pub fn length() -> Duration {
        Duration::from_secs(10)
    }

    /// The seconds shown with `left` to go: a started second counts whole,
    /// so the screen opens on the full length and never shows 0.
    #[must_use]
    pub fn seconds(left: Duration) -> u64 {
        left.as_secs() + u64::from(left.subsec_nanos() > 0)
    }

    /// The panel with `left` to go.
    #[must_use]
    pub fn rows(&self, left: Duration) -> Vec<Row> {
        vec![
            Row::Head(format!(
                "{} installs in {} s",
                self.product.name(),
                Self::seconds(left)
            )),
            Row::Gap,
            Row::Warn(format!("This erases {}", self.drives.join(", "))),
            Row::Gap,
            Row::Strong("Press any key to cancel.".into()),
        ]
    }

    /// The line the log and a text console get when it starts.
    #[must_use]
    pub fn log_line(&self, key: &str) -> String {
        format!(
            "losos-install: erasing {} in {} s; press {key} to cancel",
            self.drives.join(" "),
            Self::length().as_secs()
        )
    }

    /// The line the log and a text console get once it was cancelled.
    #[must_use]
    pub fn cancelled_line() -> &'static str {
        "losos-install: cancelled; nothing was erased"
    }

    /// The panel once it was cancelled.
    #[must_use]
    pub fn cancelled() -> Vec<Row> {
        vec![
            Row::Head("The install was cancelled".into()),
            Row::Gap,
            Row::Plain("Nothing was erased.".into()),
            Row::Gap,
            Row::Strong("Remove the stick, then press any key to restart.".into()),
        ]
    }
}

#[cfg(test)]
mod tests;
