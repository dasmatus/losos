//! Who hears of what happens to an issue. Nobody hears of their own doing.

use alloc::vec::Vec;

/// The people, by account id, an event goes to.
pub struct Audience;

impl Audience {
    /// Everyone who follows the issue but `actor`, and `also` (someone it
    /// was just given to, someone mentioned) whether they follow it or not.
    #[must_use]
    pub fn followers(following: Vec<i64>, also: &[i64], actor: Option<i64>) -> Vec<i64> {
        let mut people = following;
        for person in also {
            if !people.contains(person) {
                people.push(*person);
            }
        }
        people.retain(|person| Some(*person) != actor);
        people
    }

    /// Who hears of a comment as a comment: the followers it does not
    /// mention, who hear of it as a mention.
    #[must_use]
    pub fn of_comment(following: Vec<i64>, mentioned: &[i64], actor: Option<i64>) -> Vec<i64> {
        let mut people = Self::followers(following, &[], actor);
        people.retain(|person| !mentioned.contains(person));
        people
    }

    /// Whether `person`, mentioned in a new issue, is told: not the maker,
    /// and not the assignee, who hears that it is theirs.
    #[must_use]
    pub fn hears_mention(person: i64, actor: Option<i64>, assignee: Option<i64>) -> bool {
        Some(person) != actor && Some(person) != assignee
    }
}

#[cfg(test)]
mod tests;
