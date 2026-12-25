//! Which models a turn may ask, from the values `modules/tag.nix` hands
//! over.

use alloc::string::String;

/// The models besides an assistant's own.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Runner {
    /// `LOSOS_TAG_MODEL`: the box's own model on Ollama.
    pub model: Option<String>,
    /// `LOSOS_TAG_MESH_URL`: an OpenAI-compatible endpoint in the mesh, the
    /// llama.cpp head for a model group, asked when the box cannot answer.
    pub mesh_url: Option<String>,
    /// `LOSOS_TAG_MESH_MODEL`: the catalogue's id the head answers, else
    /// the box's own model.
    pub mesh_model: Option<String>,
}

impl Runner {
    /// From a lookup of the environment's values; a blank one is unset.
    pub fn of(lookup: impl Fn(&str) -> Option<String>) -> Self {
        let read = |name: &str| lookup(name).filter(|value| !value.trim().is_empty());
        Runner {
            model: read("LOSOS_TAG_MODEL"),
            mesh_url: read("LOSOS_TAG_MESH_URL"),
            mesh_model: read("LOSOS_TAG_MESH_MODEL"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blank_value_is_unset() {
        let runner = Runner::of(|name| match name {
            "LOSOS_TAG_MODEL" => Some("  ".into()),
            "LOSOS_TAG_MESH_URL" => Some("http://head".into()),
            _ => None,
        });
        assert_eq!(runner.model, None);
        assert_eq!(runner.mesh_url.as_deref(), Some("http://head"));
        assert_eq!(runner.mesh_model, None);
    }
}
