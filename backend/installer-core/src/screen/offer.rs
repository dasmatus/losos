//! What the installer offers to do about a problem it saw.

use super::text::Text;
use super::Row;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

/// What the installer offers to do about a problem it saw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Offer {
    /// Nothing: no problem, or a medium built to send no reports.
    None,
    /// The handbook explains it: the page's title and address.
    Documented { title: String, url: String },
    /// A report, written out on screen 7, sent with R.
    Report,
}

impl Offer {
    /// The rows that say what was seen while the install ran.
    pub(super) fn spike_rows(spikes: &[String]) -> Vec<Row> {
        if spikes.is_empty() {
            return Vec::new();
        }
        let mut rows = vec![Row::Gap, Row::Warn("While it ran".into())];
        for line in spikes {
            rows.extend(Text::rows(line, Row::Muted));
        }
        rows
    }

    pub(super) fn report_rows() -> Vec<Row> {
        vec![
            Row::Gap,
            Row::Strong("Press R to send a report of this to the LosOS developers.".into()),
            Row::Muted("Read it first on screen 7: hold Alt and press F7.".into()),
            Row::Muted("Nothing leaves this machine until you press R.".into()),
        ]
    }
}
