//! Which models a turn may ask, from the values `modules/tag.nix` hands
//! over.

use alloc::string::String;

/// The models besides an assistant's own.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, with(model, mesh_url))]
pub struct Runner {
    /// `LOSOS_TAG_MODEL`: the box's own model on Ollama.
    model: Option<String>,
    /// `LOSOS_TAG_MESH_URL`: an OpenAI-compatible endpoint in the mesh, the
    /// llama.cpp head for a model group, asked when the box cannot answer.
    mesh_url: Option<String>,
    /// `LOSOS_TAG_MESH_MODEL`: the catalogue's id the head answers, else
    /// the box's own model.
    mesh_model: Option<String>,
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
mod tests;
