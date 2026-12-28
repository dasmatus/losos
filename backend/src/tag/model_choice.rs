//! Saving an assistant with the model a person may give it. The rule is
//! `losos_ai_core::tag::model_choice`'s; here the box is asked what it
//! holds.

use super::unsloth::Unsloth;
use super::{Assistant, Tag};

impl Tag {
    /// [`Tag::put_assistant`] for a request: the model is checked first.
    pub(crate) fn save_assistant(
        &self,
        who: &str,
        admin: bool,
        next: Assistant,
    ) -> Result<(), String> {
        self.state().model_allowed(admin, &next, |model| {
            let default = Unsloth::from_env(None).ok()?;
            if *default.at().model() == model {
                return Some(true);
            }
            Unsloth::from_env(Some(model)).ok()?.has_model()
        })?;
        self.put_assistant(who, admin, next)
    }
}
