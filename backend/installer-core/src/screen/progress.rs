//! The panel while the install runs.

use super::{Product, Row, Step};
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};
use core::cmp::Ordering;

/// What the screen knows about the install while it runs.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(steps, current), set(current, network_wait), edit(activity), build)]
pub struct Progress {
    product: Product,
    steps: Vec<Step>,
    current: usize,
    drives: Vec<String>,
    tpm: bool,
    /// What the firmware did about Secure Boot, in one line.
    secure_boot: &'static str,
    /// Seconds spent waiting for the network so far, while waiting.
    network_wait: Option<u64>,
    /// Short, truthful sub-activity inside the current step.
    activity: Option<String>,
}

impl Progress {
    /// The install's steps, the current one marked. `watch_url` is where a
    /// browser can follow the install, if anywhere.
    #[must_use]
    pub fn rows(&self, watch_url: Option<&str>) -> Vec<Row> {
        let mut rows = vec![
            Row::Head(self.product.installing().into()),
            Row::Muted(format!("Onto {}", self.drives.join(", "))),
            Row::Muted(self.secure_boot.into()),
            Row::Gap,
        ];
        for (index, step) in self.steps.iter().enumerate() {
            rows.push(match index.cmp(&self.current) {
                Ordering::Less => Row::Plain(format!("✓  {}", step.todo())),
                Ordering::Equal => Row::Current(step.doing().into()),
                Ordering::Greater => Row::Muted(step.todo().into()),
            });
        }
        if let Some(activity) = &self.activity {
            rows.push(Row::Strong(format!("Now: {activity}")));
        }
        if let Some(url) = watch_url {
            rows.push(Row::Muted(format!("Watch in a browser: {url}")));
        }
        rows.push(Row::Gap);
        rows.extend(self.wait_rows());
        if !self.tpm {
            rows.extend([
                Row::Gap,
                Row::Warn("No TPM chip holds the disk key.".into()),
                Row::Muted("It goes on the unencrypted boot partition.".into()),
            ]);
        }
        rows
    }

    fn wait_rows(&self) -> Vec<Row> {
        let Some(secs) = self.network_wait else {
            return vec![Row::Muted(
                "Leave the machine on. The install needs no answers from here.".into(),
            )];
        };
        vec![
            Row::Warn(format!("No network yet ({secs} s)")),
            Row::Muted("Plug in an Ethernet cable; the install goes on by itself.".into()),
            Row::Muted("For Wi-Fi, press Alt+F2 and run nmtui there.".into()),
        ]
    }
}

#[cfg(test)]
mod tests;
