//! Linear's priorities, 0 to 4: none, urgent, high, medium, low.

use super::Refused;

/// What a priority's number means.
pub struct Priority;

impl Priority {
    /// Whether the number is a priority.
    #[must_use]
    pub fn valid(priority: i64) -> bool {
        (0..=4).contains(&priority)
    }

    /// Take a priority the store is to keep.
    ///
    /// # Errors
    /// When it is not 0 to 4.
    pub fn check(priority: i64) -> Result<(), Refused> {
        if Self::valid(priority) {
            Ok(())
        } else {
            Err(Refused::Priority)
        }
    }

    /// The rank a priority sorts by: urgent 0, ..., low 3, none 4.
    #[must_use]
    pub fn rank(priority: i64) -> i64 {
        if priority == 0 {
            4
        } else {
            priority - 1
        }
    }

    /// The word an issue's history uses.
    #[must_use]
    pub fn name(priority: i64) -> &'static str {
        match priority {
            ..=0 => "none",
            1 => "urgent",
            2 => "high",
            3 => "medium",
            4.. => "low",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;
    use alloc::vec;

    #[test]
    fn priorities_sort_urgent_first_none_last() {
        let mut ps = vec![0, 4, 1, 3, 2];
        ps.sort_by_key(|p| Priority::rank(*p));
        assert_eq!(ps, vec![1, 2, 3, 4, 0]);
    }

    #[test]
    fn a_priority_has_a_word_and_a_range() {
        let words: vec::Vec<_> = (0..=4).map(Priority::name).collect();
        assert_eq!(words, ["none", "urgent", "high", "medium", "low"]);
        assert_eq!(Priority::check(4), Ok(()));
        assert_eq!(
            Priority::check(5).unwrap_err().to_string(),
            "a priority is 0 to 4"
        );
    }
}
