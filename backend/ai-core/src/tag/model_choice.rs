//! Which model a person may give an assistant. The first ask of an
//! assistant downloads the model it names, gigabytes onto the box's own
//! disk: only an administrator may cause that, and anyone else picks from
//! the models the box already holds.

use alloc::string::String;

use super::model::ModelName;
use super::{Assistant, State};

/// The model an assistant is being saved with.
struct ModelChoice<'a> {
    wanted: &'a str,
    /// What the assistant ran on before, `None` for a new one.
    before: Option<&'a str>,
}

impl ModelChoice<'_> {
    /// Whether saving it can never start a download: the box's default, or
    /// what the assistant has already.
    fn unchanged(&self) -> bool {
        let wanted = ModelName::saved(self.wanted);
        wanted.is_empty()
            || self
                .before
                .is_some_and(|had| ModelName::saved(had) == wanted)
    }

    fn allowed(&self, admin: bool, held: impl FnOnce(&str) -> Option<bool>) -> Result<(), String> {
        if admin || self.unchanged() {
            return Ok(());
        }
        match held(ModelName::saved(self.wanted)) {
            Some(true) => Ok(()),
            Some(false) => Err(
                "Only an administrator can have the box download a model. Pick one it already has."
                    .into(),
            ),
            None => Err("The box could not check which models it has. Try again later.".into()),
        }
    }
}

impl State {
    /// Whether the caller may save `next` with the model it names. `held`
    /// says whether the box has a model, `None` when it cannot tell.
    /// # Errors
    /// The reason, when the model is refused.
    pub fn model_allowed(
        &self,
        admin: bool,
        next: &Assistant,
        held: impl FnOnce(&str) -> Option<bool>,
    ) -> Result<(), String> {
        let before = self.assistants().iter().find(|a| *a.slug() == *next.slug());
        ModelChoice {
            wanted: next.model(),
            before: before.map(|a| a.model().as_str()),
        }
        .allowed(admin, held)
    }
}

#[cfg(test)]
mod tests;
