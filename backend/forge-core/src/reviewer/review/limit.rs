//! How much one review reads and says.

/// The bounds of a review.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Limit {
    /// The longest piece of a file the model is shown, in lines. A small model
    /// reads short pieces better, and at about 45 tokens a second on two cores
    /// each one costs some 10 to 20 seconds.
    PieceLines,
    /// The most pieces one review asks about. A larger pull request is reviewed
    /// in its first files, and the review says which ones it left.
    Pieces,
    /// The most comments one file gets.
    FileComments,
    /// The most comments one review leaves.
    Comments,
}

impl Limit {
    pub(super) fn value(self) -> usize {
        match self {
            Limit::PieceLines => 80,
            Limit::Pieces => 24,
            Limit::FileComments => 4,
            Limit::Comments => 12,
        }
    }
}
