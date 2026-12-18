//! Rule 6: every member takes the workspace's lints and sets none of its
//! own. Read from the manifest's text, a table header per line.

use crate::rule::{Finding, Rule};

/// Checks one member's Cargo.toml.
pub(crate) struct ManifestCheck;

impl ManifestCheck {
    fn header(line: &str) -> Option<&str> {
        let line = line.trim();
        line.strip_prefix('[')?.strip_suffix(']').map(str::trim)
    }

    fn is_workspace_true(line: &str) -> bool {
        let compact: String = line
            .split('#')
            .next()
            .unwrap_or("")
            .split_whitespace()
            .collect();
        compact == "workspace=true"
    }

    pub(crate) fn check(text: &str) -> Vec<Finding> {
        let mut findings = Vec::new();
        let mut in_lints = false;
        let mut inherits = false;
        for line in text.lines() {
            if let Some(header) = Self::header(line) {
                in_lints = header == "lints";
                if header.starts_with("lints.") {
                    findings.push(Finding::new(
                        Rule::LocalLints,
                        format!("own table [{header}]"),
                    ));
                }
            } else if in_lints && Self::is_workspace_true(line) {
                inherits = true;
            } else if in_lints && !line.trim().is_empty() && !line.trim_start().starts_with('#') {
                findings.push(Finding::new(
                    Rule::LocalLints,
                    format!("[lints] sets `{}`", line.trim()),
                ));
            }
        }
        if !inherits {
            findings.push(Finding::new(
                Rule::LocalLints,
                "no `[lints] workspace = true`",
            ));
        }
        findings
    }
}
