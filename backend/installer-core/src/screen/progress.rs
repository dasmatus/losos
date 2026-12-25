//! The panel while the install runs.

use super::{Row, Step};
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};
use core::cmp::Ordering;

/// What the screen knows about the install while it runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progress {
    pub steps: Vec<Step>,
    pub current: usize,
    pub drives: Vec<String>,
    pub tpm: bool,
    /// Seconds spent waiting for the network so far, while waiting.
    pub network_wait: Option<u64>,
    /// Short, truthful sub-activity inside the current step.
    pub activity: Option<String>,
}

impl Progress {
    /// The install's steps, the current one marked. `watch_url` is where a
    /// browser can follow the install, if anywhere.
    #[must_use]
    pub fn rows(&self, watch_url: Option<&str>) -> Vec<Row> {
        let mut rows = vec![
            Row::Head("Installing LosOS".into()),
            Row::Muted(format!("Onto {}", self.drives.join(", "))),
            Row::Gap,
        ];
        for (index, step) in self.steps.iter().enumerate() {
            rows.push(match index.cmp(&self.current) {
                Ordering::Less => Row::Plain(format!("✓  {}", step.todo)),
                Ordering::Equal => Row::Current(step.doing.into()),
                Ordering::Greater => Row::Muted(step.todo.into()),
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
mod tests {
    use super::{Progress, Row, Step};
    use alloc::vec;

    #[test]
    fn progress_marks_done_current_and_waiting_steps() {
        let rows = Progress {
            steps: vec![Step::download(), Step::disks(), Step::seal()],
            current: 1,
            drives: vec!["/dev/vdb".into(), "/dev/vdc".into()],
            tpm: true,
            network_wait: None,
            activity: None,
        }
        .rows(Some("http://box.local"));
        assert_eq!(rows[1], Row::Muted("Onto /dev/vdb, /dev/vdc".into()));
        assert_eq!(rows[3], Row::Plain("✓  Download LosOS".into()));
        assert_eq!(
            rows[4],
            Row::Current("Erasing and encrypting the disks".into())
        );
        assert_eq!(
            rows[5],
            Row::Muted("Seal the disk key to the TPM chip".into())
        );
        assert_eq!(
            rows[6],
            Row::Muted("Watch in a browser: http://box.local".into())
        );
        assert!(!rows.iter().any(|row| matches!(row, Row::Warn(_))));
    }

    #[test]
    fn progress_says_when_it_waits_for_a_network_and_when_there_is_no_tpm() {
        let rows = Progress {
            steps: vec![Step::download()],
            current: 0,
            drives: vec!["/dev/sda".into()],
            tpm: false,
            network_wait: Some(12),
            activity: Some("Resolving github.com".into()),
        }
        .rows(None);
        assert!(rows.contains(&Row::Warn("No network yet (12 s)".into())));
        assert!(rows.contains(&Row::Strong("Now: Resolving github.com".into())));
        assert!(rows.contains(&Row::Warn("No TPM chip holds the disk key.".into())));
    }
}
