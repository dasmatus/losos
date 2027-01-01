//! LosOS Chat's confidentiality check, as an assistant knows it. The check
//! itself runs in each person's browser (`admin-ui/app/src/chat/sensitive`).

/// The check that can hold a person's Send button.
#[derive(Debug, Clone, Copy)]
pub(super) struct ConfidentialityCheck;

impl ConfidentialityCheck {
    /// What an assistant is told of it. An assistant's reasoning is drawn in
    /// the room above its answer, so the same rule holds for both.
    #[must_use]
    pub(super) fn text() -> &'static str {
        "A confidentiality classifier runs in LosOS Chat. It flags: health; sexual orientation, \
religion, politics, union membership, ethnicity, genetics; criminal records; ID and birth \
numbers; card and bank account details; tax matters; lawyer's, trade and NDA secrets; inside \
information; passwords, PINs, API keys and recovery phrases. A person's flagged message cannot \
be sent until they switch to SDSMM or press \"This isn't confidential\". The room sees your \
reasoning as well as your reply. In both, never write out a flagged detail, not even to think \
about it: say where it is kept."
    }
}
