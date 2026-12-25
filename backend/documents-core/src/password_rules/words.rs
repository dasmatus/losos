//! Words a password holds: an administrator's own, the months, the moon.

use alloc::{format, string::String, vec::Vec};

use super::limits::Limit;

/// A rule's words, found whatever their case.
#[derive(losos_fields::Fields)]
#[fields(names(lang), new)]
pub(super) struct Words<'a, Word>(&'a [Word]);

impl<Word: AsRef<str>> Words<'_, Word> {
    pub(super) fn validate(&self) -> Result<(), String> {
        if self.0.is_empty() || self.0.len() > Limit::Words.size() {
            return Err(format!("a rule has 1 to {} words", Limit::Words.size()));
        }
        let fits = |word: &Word| {
            let length = word.as_ref().chars().count();
            (1..=Limit::Characters.size()).contains(&length)
                && !word.as_ref().chars().any(char::is_control)
                && !word.as_ref().trim().is_empty()
        };
        if self.0.iter().all(fits) {
            Ok(())
        } else {
            Err(format!(
                "a word is one line of 1 to {} characters",
                Limit::Characters.size()
            ))
        }
    }

    /// How many times any of the words stands in `text`.
    pub(super) fn found(&self, text: &str) -> usize {
        let text = text.to_lowercase();
        self.0
            .iter()
            .map(|word| text.matches(&word.as_ref().to_lowercase()).count())
            .sum()
    }
}

pub(super) struct Calendar;

impl Calendar {
    /// English, Slovak and German, the languages of the admin pages.
    pub(super) fn names_a_month(text: &str) -> bool {
        let months: Vec<&str> = "january february march april may june july august september \
             october november december január február marec apríl máj jún júl september \
             október januar februar märz mai juni juli oktober dezember"
            .split_whitespace()
            .collect();
        Words(&months).found(text) > 0
    }
}

/// The moon, from the mean length of its month.
pub(super) struct Moon;

impl Moon {
    /// The phase at `now`, 0 for the new moon to 7.
    fn phase(now: u64) -> usize {
        // A new moon, 6 January 2000 at 18:14 UTC, and 29.53 days.
        let (new_moon, month) = (947_182_440, 2_551_443);
        let age = now.saturating_sub(new_moon) % month;
        usize::try_from((age * 16 / month).div_ceil(2) % 8).unwrap_or(0)
    }

    /// Whether `text` holds the moon of today, or of a day either way: the
    /// sky does not change its look at a stroke.
    pub(super) fn shows(text: &str, now: u64) -> bool {
        let day = 24 * 60 * 60;
        let looks = ["🌑", "🌒", "🌓", "🌔", "🌕", "🌖", "🌗", "🌘"];
        [now.saturating_sub(day), now, now + day]
            .into_iter()
            .any(|moment| text.contains(looks[Self::phase(moment)]))
    }
}
