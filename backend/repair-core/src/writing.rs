//! How a model writes what people read in LosOS's pages.

/// The rule every AI feature's prompt carries.
pub(crate) struct Writing;

impl Writing {
    pub(crate) fn rule() -> &'static str {
        "LosOS shows your text in the font Slop Sans, which draws a red line under phrases that \
language models overuse. Write so that nothing gets underlined: plain words, short sentences, \
the fact itself first. No praise, no filler, no summary of what you just said, no em dashes."
    }
}
