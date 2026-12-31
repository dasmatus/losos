//! An answer that repeats what a manual says. At the usual settings the small
//! model added a step of its own to the handbook's ("select Erase first").

use serde_json::{json, Value};

/// The settings that keep an answer close to its material.
pub struct Steady;

impl Steady {
    fn temperature() -> f64 {
        0.2
    }

    /// Change the settings in `asked`: Ollama's `options`, or the body of an
    /// OpenAI-style request, which hold them under the same names. Without
    /// the penalty the words of the material may come back as they are.
    pub fn ask(asked: &mut Value) {
        asked["temperature"] = json!(Self::temperature());
        asked["presence_penalty"] = json!(0.0);
    }
}

#[cfg(test)]
mod tests;
