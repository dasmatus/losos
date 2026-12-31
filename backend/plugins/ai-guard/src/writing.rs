//! What every AI feature is told about its wording. LosOS draws text in
//! Slop Sans, a font that underlines stock AI phrases, so an answer should
//! hold none. The rule is short: a small box reads it with each ask.

use alloc::format;
use alloc::string::String;

/// The rule on wording, for the system prompt of every AI feature.
#[derive(Debug, Clone, Copy)]
pub struct Writing;

impl Writing {
    /// The rule by itself. It names no language, so an answer keeps its own.
    #[must_use]
    pub fn rule() -> &'static str {
        "The person reads your text in Slop Sans, a font that underlines AI clichés in red. In \
         any language, write short, plain sentences with facts. Leave out hype (\"excited to \
         announce\", \"game-changer\"), stock openings and endings (\"I hope this helps\", \"in \
         conclusion\") and \"not just X but Y\". Never mention the font."
    }

    /// The system prompt `system` with the rule after it.
    #[must_use]
    pub fn with(system: &str) -> String {
        format!("{}\n\n{}", system.trim_end(), Self::rule())
    }

    /// `system` unchanged, where its author has decided: the rule is in it,
    /// or the text beside it says why not.
    #[must_use]
    pub fn left_to(system: &str) -> &str {
        system
    }
}

#[cfg(test)]
mod tests;
