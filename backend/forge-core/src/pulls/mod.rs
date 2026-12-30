//! Pull requests and code review: what may be asked, by whom, what a
//! merge writes, and how the pages are told about it. Reading the branches
//! and keeping the records is the caller's.

mod auto_merge;
mod branches;
mod check_tally;
mod comparison;
mod editing;
mod ends;
mod field;
mod label_names;
mod merge_ask;
mod merge_message;
mod opening;
mod overview;
mod page;
mod pushed;
mod refusal;
mod replacement;
mod review_ask;
mod reviewer_refusal;
mod rights;
mod shown_lines;
mod stack;
mod template;
mod verdicts;
mod views;

pub use auto_merge::{Fit, Readiness, Wait};
pub use branches::Branches;
pub use check_tally::{CheckTally, TallyState};
pub use comparison::Comparison;
pub use editing::{EditPull, Turn};
pub use ends::{Ends, Standing};
pub use field::Field;
pub use label_names::LabelNames;
pub use merge_ask::{MergeAsk, MergeStyle};
pub use merge_message::MergeMessage;
pub use opening::NewPull;
pub use overview::{PullOverview, ReviewStanding};
pub use page::PullPage;
pub use pushed::Pushed;
pub use refusal::{Refusal, Why};
pub use replacement::Replacement;
pub use review_ask::{NewLine, NewReview};
pub use reviewer_refusal::ReviewerRefusal;
pub use rights::Rights;
pub use shown_lines::ShownLines;
pub use stack::{StackPlace, Stacks};
pub use template::Template;
pub use verdicts::{Verdict, Verdicts};
pub use views::Views;

#[cfg(test)]
mod tests;

/// How much of a pull request's history is read.
pub struct History;

impl History {
    /// The most commits a pull request's page lists.
    #[must_use]
    pub fn longest() -> usize {
        250
    }
}
