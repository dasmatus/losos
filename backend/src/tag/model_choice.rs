//! Which model a person may give an assistant.
//!
//! The first ask of an assistant downloads the model it names, gigabytes
//! onto the box's own disk. Only an administrator may cause that; anyone
//! else picks from the models the box already holds.

use super::unsloth::{ollama_model, Unsloth};
use super::{Assistant, Tag};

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
        let wanted = ollama_model(self.wanted);
        wanted.is_empty() || self.before.is_some_and(|had| ollama_model(had) == wanted)
    }

    /// `held` says whether the box has the model, `None` when it cannot tell.
    fn allowed(&self, admin: bool, held: impl FnOnce(&str) -> Option<bool>) -> Result<(), String> {
        if admin || self.unchanged() {
            return Ok(());
        }
        match held(&ollama_model(self.wanted)) {
            Some(true) => Ok(()),
            Some(false) => Err(
                "Only an administrator can have the box download a model. Pick one it already has."
                    .into(),
            ),
            None => Err("The box could not check which models it has. Try again later.".into()),
        }
    }
}

impl Tag {
    /// [`Tag::put_assistant`] for a request: the model is checked first.
    pub(crate) fn save_assistant(
        &self,
        who: &str,
        admin: bool,
        next: Assistant,
    ) -> Result<(), String> {
        self.model_allowed(admin, &next, |model| {
            let default = Unsloth::from_env(None).ok()?;
            if default.model == model {
                return Some(true);
            }
            Unsloth::from_env(Some(model)).ok()?.has_model()
        })?;
        self.put_assistant(who, admin, next)
    }

    fn model_allowed(
        &self,
        admin: bool,
        next: &Assistant,
        held: impl FnOnce(&str) -> Option<bool>,
    ) -> Result<(), String> {
        let state = self.locked();
        let before = state.assistants.iter().find(|a| a.slug == next.slug);
        ModelChoice {
            wanted: &next.model,
            before: before.map(|a| a.model.as_str()),
        }
        .allowed(admin, held)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Garden;

    impl Garden {
        fn tag(name: &str) -> Tag {
            let file = format!("losos-model-choice-{}-{name}.json", std::process::id());
            Tag::new(std::env::temp_dir().join(file))
        }

        fn assistant(model: &str) -> Assistant {
            serde_json::from_value(serde_json::json!({
                "slug": "gardener",
                "display": "Gardener",
                "clearance": super::super::DEFAULT_CLEARANCE,
                "owner": "eva",
                "model": model,
            }))
            .unwrap()
        }

        /// Holds `gemma3:1b` and nothing else.
        fn holds(model: &str) -> Option<bool> {
            (!model.is_empty()).then_some(model == "gemma3:1b")
        }
    }

    #[test]
    fn a_person_cannot_have_the_box_download_a_model() {
        let tag = Garden::tag("download");
        let next = Garden::assistant("llama3:70b");
        let refused = tag.model_allowed(false, &next, Garden::holds).unwrap_err();
        assert!(refused.contains("Only an administrator"), "{refused}");
        assert!(tag.model_allowed(true, &next, Garden::holds).is_ok());
    }

    #[test]
    fn a_person_picks_the_default_or_a_model_the_box_holds() {
        let tag = Garden::tag("held");
        for model in ["", "  ", "gemma3:1b"] {
            let next = Garden::assistant(model);
            assert!(tag.model_allowed(false, &next, Garden::holds).is_ok());
        }
    }

    #[test]
    fn a_person_still_edits_an_assistant_whose_model_an_administrator_chose() {
        let tag = Garden::tag("kept");
        tag.put_assistant("eva", true, Garden::assistant("llama3:70b"))
            .unwrap();
        let next = Garden::assistant("llama3:70b");
        assert!(tag.model_allowed(false, &next, |_| None).is_ok());
        let other = Garden::assistant("llama3:8b");
        assert!(tag.model_allowed(false, &other, Garden::holds).is_err());
    }

    #[test]
    fn a_box_that_cannot_tell_refuses() {
        let tag = Garden::tag("unknown");
        let next = Garden::assistant("gemma3:1b");
        let refused = tag.model_allowed(false, &next, |_| None).unwrap_err();
        assert!(refused.contains("could not check"), "{refused}");
    }
}
