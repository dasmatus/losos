//! How much of each thing one box's LosOS Tag holds.

/// A count, or a length in characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    /// Characters of an area's ref.
    RefChars,
    /// Characters of an assistant's or a skill's name.
    DisplayChars,
    Areas,
    Assistants,
    Skills,
    /// Characters of a skill's or a persona's instructions.
    SkillChars,
    /// Characters of an assistant's own model id.
    ModelChars,
    /// MCP servers one assistant may name.
    Mcps,
    /// Finished asks the file keeps, the oldest giving way.
    Conversations,
    /// Asks the file holds at once, the oldest giving way.
    Jobs,
    /// Characters of one turn's answer.
    AnswerChars,
}

impl Limit {
    #[must_use]
    pub fn count(self) -> usize {
        match self {
            Limit::RefChars => 255,
            Limit::Areas | Limit::Conversations => 512,
            Limit::Assistants => 16,
            Limit::Skills | Limit::DisplayChars => 64,
            Limit::SkillChars => 2_000,
            Limit::ModelChars => 200,
            Limit::Mcps => 32,
            Limit::Jobs => 128,
            Limit::AnswerChars => 20_000,
        }
    }
}
