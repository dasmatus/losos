//! One passage's score, and when it is good enough. The numbers were set by
//! asking the real handbook real questions in its three languages.

/// How much is given to the model.
#[derive(Clone, Copy)]
pub(super) enum Limit {
    Parts = 3,
    /// Two cores read some 200 tokens a second, so this is about two seconds.
    Letters = 1800,
}

/// What adds to a score.
#[derive(Clone, Copy)]
pub(super) enum Weight {
    /// The question names the whole title of the page.
    Title,
    /// The passage opens its page, where a page says what it is about.
    Opening,
    /// How close to the best another passage has to be.
    NextBest,
}

impl Weight {
    /// How often a word in the title or the heading counts.
    pub(super) fn heading() -> u32 {
        3
    }

    pub(super) fn value(self) -> f64 {
        match self {
            Weight::Title => 4.0,
            Weight::Opening => 1.5,
            Weight::NextBest => 0.6,
        }
    }

    /// BM25's share for a word that is there `count` times in a passage
    /// `length` times as long as the average one.
    pub(super) fn word(count: f64, length: f64) -> f64 {
        count * 2.2 / (count + 1.2 * (0.4 + 0.6 * length))
    }
}

/// How well one passage answers.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(get(total), new)]
pub(super) struct Score {
    total: f64,
    /// How much of what was asked it holds, from 0 to 1.
    coverage: f64,
    matched: u32,
    in_title: bool,
}

impl Score {
    /// Whether it may be shown to the model. A question that names neither
    /// LosOS nor the box needs more: "deadline" is somewhere in the handbook
    /// too, and the person asked about their own file.
    pub(super) fn answers(&self, names_the_box: bool) -> bool {
        self.coverage >= 0.66
            && self.total >= 6.5
            && (names_the_box || self.matched >= 2 || self.in_title)
    }
}
