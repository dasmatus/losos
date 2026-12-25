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
        let before = self.assistants.iter().find(|a| a.slug == next.slug);
        ModelChoice {
            wanted: &next.model,
            before: before.map(|a| a.model.as_str()),
        }
        .allowed(admin, held)
    }
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::Garden;
    use super::*;

    fn with_model(model: &str) -> Assistant {
        Assistant {
            model: model.into(),
            ..Garden::gardener()
        }
    }

    /// Holds `gemma3:1b` and nothing else.
    fn holds(model: &str) -> Option<bool> {
        (!model.is_empty()).then_some(model == "gemma3:1b")
    }

    #[test]
    fn a_person_cannot_have_the_box_download_a_model() {
        let state = State::seeded();
        let next = with_model("llama3:70b");
        let refused = state.model_allowed(false, &next, holds).unwrap_err();
        assert!(refused.contains("Only an administrator"), "{refused}");
        assert!(state.model_allowed(true, &next, holds).is_ok());
    }

    #[test]
    fn a_person_picks_the_default_or_a_model_the_box_holds() {
        for model in ["", "  ", "gemma3:1b"] {
            let next = with_model(model);
            assert!(State::seeded().model_allowed(false, &next, holds).is_ok());
        }
    }

    #[test]
    fn a_person_still_edits_an_assistant_whose_model_an_administrator_chose() {
        let mut state = State::seeded();
        state
            .put_assistant("eva", true, with_model("llama3:70b"))
            .unwrap();
        let next = with_model("llama3:70b");
        assert!(state.model_allowed(false, &next, |_| None).is_ok());
        let other = with_model("llama3:8b");
        assert!(state.model_allowed(false, &other, holds).is_err());
    }

    #[test]
    fn a_box_that_cannot_tell_refuses() {
        let next = with_model("gemma3:1b");
        let refused = State::seeded()
            .model_allowed(false, &next, |_| None)
            .unwrap_err();
        assert!(refused.contains("could not check"), "{refused}");
    }
}
