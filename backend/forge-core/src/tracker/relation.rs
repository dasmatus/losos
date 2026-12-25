//! How two issues relate, told from either end.

use super::records::Relation;
use super::Refused;
use alloc::string::{String, ToString};

impl Relation {
    /// A stored kind as seen from the issue it is listed on; `inverse` when
    /// that is the far end.
    #[must_use]
    pub fn seen(kind: String, inverse: bool) -> String {
        match (kind.as_str(), inverse) {
            ("blocks", true) => "blocked_by".to_string(),
            ("duplicates", true) => "duplicated_by".to_string(),
            _ => kind,
        }
    }

    /// `kind` as seen from `from` (`blocks`, `blocked_by`, `relates`,
    /// `duplicates`), as it is stored: its two ends and its stored kind.
    ///
    /// # Errors
    /// When `kind` is none of these.
    pub fn stored(kind: &str, from: i64, to: i64) -> Result<(i64, i64, &'static str), Refused> {
        match kind {
            "blocks" => Ok((from, to, "blocks")),
            "blocked_by" => Ok((to, from, "blocks")),
            "relates" => Ok((from, to, "relates")),
            "duplicates" => Ok((from, to, "duplicates")),
            other => Err(Refused::Relation(other.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_relation_reads_from_both_ends() {
        assert_eq!(Relation::stored("blocked_by", 1, 2), Ok((2, 1, "blocks")));
        assert_eq!(Relation::seen("blocks".into(), true), "blocked_by");
        assert_eq!(Relation::seen("blocks".into(), false), "blocks");
        assert_eq!(Relation::seen("relates".into(), true), "relates");
        assert_eq!(
            Relation::stored("likes", 1, 2).unwrap_err().to_string(),
            "likes is not a relation"
        );
    }
}
