//! Birthdays, with and without a year.

use alloc::format;
use alloc::string::String;

use super::Contact;

impl Contact {
    /// A birthday as `YYYY-MM-DD` or `--MM-DD`, from what cards write:
    /// `1990-01-02`, `19900102`, `--0102`, `--01-02`, with or without a time.
    #[must_use]
    pub fn birthday_of(said: &str) -> Option<String> {
        let date = said.trim().split('T').next().unwrap_or("");
        let digits: String = date.chars().filter(char::is_ascii_digit).collect();
        if date.starts_with("--") && digits.len() == 4 {
            let (month, day) = digits.split_at(2);
            return Self::in_a_year(month, day).then(|| format!("--{month}-{day}"));
        }
        if digits.len() == 8 && !date.starts_with('-') {
            let (year, rest) = digits.split_at(4);
            let (month, day) = rest.split_at(2);
            return Self::in_a_year(month, day).then(|| format!("{year}-{month}-{day}"));
        }
        None
    }

    fn in_a_year(month: &str, day: &str) -> bool {
        month
            .parse::<u32>()
            .is_ok_and(|month| (1..=12).contains(&month))
            && day.parse::<u32>().is_ok_and(|day| (1..=31).contains(&day))
    }
}
