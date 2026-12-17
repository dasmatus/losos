//! Rule 3, doc comments of at most five lines, read from the text: a run
//! of `///`, `//!` or `#[doc = ...]` lines, or one `/** */` or `/*! */`
//! block, is one doc comment.

use crate::rule::{Finding, Limit, Rule};

/// What kind of doc line a line is, so a run ends where the kind changes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum DocLine {
    Outer,
    Inner,
    Attribute,
    BlockStart,
}

/// Counts the doc comments of one file that run over the limit.
pub(crate) struct DocCommentCheck;

impl DocCommentCheck {
    fn kind(line: &str) -> Option<DocLine> {
        let trimmed = line.trim_start();
        if trimmed.starts_with("////") || trimmed.starts_with("/***") {
            None
        } else if trimmed.starts_with("///") {
            Some(DocLine::Outer)
        } else if trimmed.starts_with("//!") {
            Some(DocLine::Inner)
        } else if trimmed.starts_with("#[doc =") || trimmed.starts_with("#![doc =") {
            Some(DocLine::Attribute)
        } else if trimmed.starts_with("/**") || trimmed.starts_with("/*!") {
            Some(DocLine::BlockStart)
        } else {
            None
        }
    }

    fn finding(start: usize, length: usize) -> Finding {
        Finding::new(
            Rule::LongDocComment,
            format!("line {}: doc comment of {length} lines", start + 1),
        )
    }

    /// Every doc comment longer than the limit, with the line it starts on.
    pub(crate) fn check(text: &str) -> Vec<Finding> {
        let lines: Vec<&str> = text.lines().collect();
        let limit = Limit::DocCommentLines.value();
        let mut findings = Vec::new();
        let mut index = 0;
        while index < lines.len() {
            let Some(kind) = Self::kind(lines[index]) else {
                index += 1;
                continue;
            };
            let length = if kind == DocLine::BlockStart {
                Self::block_length(&lines[index..])
            } else {
                lines[index..]
                    .iter()
                    .take_while(|line| Self::kind(line) == Some(kind))
                    .count()
            };
            if length > limit {
                findings.push(Self::finding(index, length));
            }
            index += length.max(1);
        }
        findings
    }

    fn block_length(lines: &[&str]) -> usize {
        let first = lines[0].trim_start();
        if first[3..].contains("*/") {
            return 1;
        }
        lines
            .iter()
            .skip(1)
            .position(|line| line.contains("*/"))
            .map_or(lines.len(), |end| end + 2)
    }
}
