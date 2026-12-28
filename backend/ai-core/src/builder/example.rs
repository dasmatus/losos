//! An answer that is one of the instructions' own examples, sent back.

use alloc::collections::BTreeSet;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::Kind;

impl Kind {
    /// The example in the instructions that `code` repeats, as that
    /// example's request: four in five of its lines are the example's. An
    /// example checks clean, and is not what the owner asked for, unless
    /// they asked for much the same (two words of four letters or more in
    /// common with its request).
    pub(crate) fn copied_example(self, code: &str, request: &str) -> Option<String> {
        let answer = Self::lines(code);
        if answer.is_empty() {
            return None;
        }
        let asked = Self::words(request);
        let turns = self.messages();
        turns.windows(2).find_map(|pair| {
            let (ask, said) = (&pair[0], &pair[1]);
            if ask["role"] != "user" || said["role"] != "assistant" {
                return None;
            }
            let example_request = ask["content"].as_str()?.split("\n\n").next()?.trim();
            let example: BTreeSet<String> =
                Self::lines(said["content"].as_str()?).into_iter().collect();
            let same = answer.iter().filter(|line| example.contains(*line)).count();
            let copied = same * 5 >= answer.len() * 4;
            let alike = Self::words(example_request).intersection(&asked).count() >= 2;
            (copied && !alike).then(|| example_request.to_string())
        })
    }

    /// The lines worth comparing: four characters or more.
    fn lines(text: &str) -> Vec<String> {
        text.lines()
            .map(str::trim)
            .filter(|line| line.chars().count() >= 4)
            .map(str::to_string)
            .collect()
    }

    /// The words worth comparing: four letters or more, in lower case.
    fn words(text: &str) -> BTreeSet<String> {
        text.split(|letter: char| !letter.is_alphanumeric())
            .filter(|word| word.chars().count() >= 4)
            .map(str::to_lowercase)
            .collect()
    }
}
