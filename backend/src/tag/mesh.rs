//! Asking the mesh's head, the fallback a turn asks when the box cannot
//! answer. The question and the reading of its answer are
//! `losos_ai_core::tag::mesh`'s.

pub(super) use losos_ai_core::tag::mesh::MeshHead;

use super::post_json::PostJson;

/// One question to the mesh's head.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub(super) struct MeshTurn<'a>(MeshHead<'a>);

impl MeshTurn<'_> {
    /// One non-streaming turn.
    pub(super) fn answer(&self, prompt: &str) -> Result<String, String> {
        let answer = PostJson::new(&self.0.address(), &self.0.question(prompt), 1700)
            .answer(MeshHead::most_bytes())
            .map_err(|e| format!("the mesh head did not answer: {e}"))?;
        MeshHead::read(&answer)
    }
}

#[cfg(test)]
mod tests;
