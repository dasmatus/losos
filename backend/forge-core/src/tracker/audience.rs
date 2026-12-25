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
mod tests {
    use super::Audience;
    use alloc::vec;

    #[test]
    fn everyone_hears_once_but_the_one_who_did_it() {
        assert_eq!(
            Audience::followers(vec![1, 2, 3], &[3, 4, 1], Some(1)),
            [2, 3, 4]
        );
        assert_eq!(Audience::followers(vec![1, 2], &[], None), [1, 2]);
    }

    #[test]
    fn the_mentioned_do_not_hear_of_the_comment_too() {
        assert_eq!(Audience::of_comment(vec![1, 2, 3], &[2], Some(1)), [3]);
        assert!(Audience::hears_mention(2, Some(1), Some(3)));
        assert!(!Audience::hears_mention(3, Some(1), Some(3)));
        assert!(!Audience::hears_mention(1, Some(1), None));
    }
}
