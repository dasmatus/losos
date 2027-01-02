//! Reading the journal since the last look.

use super::{model, Reading};
use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::Value;

// ── The scan ────────────────────────────────────────────────────────────

/// Reading the journal since the last look.
pub(super) struct Journal;

impl Journal {
    /// The journal entries since `cursor` that can name a problem, oldest
    /// first, and the cursor after the last one.
    pub(super) fn read_journal(cursor: Option<&str>) -> (Vec<Value>, Option<String>) {
        let mut args: Vec<String> = ["--no-pager", "--output=json", "--quiet"]
            .into_iter()
            .map(str::to_owned)
            .collect();
        match cursor {
            Some(c) => args.push(format!("--after-cursor={c}")),
            // The first scan looks back a day: a box that just got this plugin
            // has its last night's problems still to tell.
            None => args.push("--since=-1d".to_owned()),
        }
        // Two of systemd's messages, or anything the kernel said. The same
        // field twice is an OR, and `+` joins the two groups.
        args.extend([
            format!("MESSAGE_ID={}", model::PROCESS_EXIT),
            format!("MESSAGE_ID={}", model::FAILURE_RESULT),
            "+".to_owned(),
            "_TRANSPORT=kernel".to_owned(),
        ]);
        let Some(text) = Reading::run("journalctl", &args) else {
            return (Vec::new(), cursor.map(str::to_owned));
        };
        let entries: Vec<Value> = text
            .lines()
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect();
        let last = entries
            .iter()
            .rev()
            .find_map(|e| e["__CURSOR"].as_str().map(str::to_owned))
            .or_else(|| cursor.map(str::to_owned));
        (entries, last)
    }
}
