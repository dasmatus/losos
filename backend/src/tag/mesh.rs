//! The mesh's head, the fallback a turn asks when the box cannot answer: an
//! OpenAI-compatible endpoint the edge runs for a model group, never a
//! hosted service.

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{json, Value};

/// The mesh's head for one model: the llama.cpp server the edge runs for a
/// model group, answering `/chat/completions`.
pub(super) struct MeshHead<'a> {
    /// The endpoint, without the `/chat/completions` path.
    pub url: &'a str,
    /// The model the head serves.
    pub model: &'a str,
}

impl MeshHead<'_> {
    /// One non-streaming turn. The body goes to curl on stdin, never as an
    /// argument other processes on the box could read in `/proc`.
    pub(super) fn turn(&self, prompt: &str) -> Result<String, String> {
        let url = self.url.trim_end_matches('/');
        let call = json!({
            "model": self.model,
            "stream": false,
            "messages": [
                { "role": "system", "content": "You are LosOS Tag. Answer from the material alone." },
                { "role": "user", "content": prompt },
            ],
        });
        let mut child = Command::new("curl")
            .args(["-fsS", "--max-time", "1700", "-X", "POST"])
            .args(["-H", "Content-Type: application/json"])
            .args(["--data-binary", "@-"])
            .arg(format!("{url}/chat/completions"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("the mesh head did not answer: {e}"))?;
        // The head reads the whole body before it answers, so this cannot
        // block on a full pipe in the other direction.
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(call.to_string().as_bytes())
                .map_err(|e| format!("the mesh head did not take the question: {e}"))?;
        }
        let out = child
            .wait_with_output()
            .map_err(|e| format!("the mesh head did not answer: {e}"))?;
        let answer: Value = serde_json::from_slice(&out.stdout)
            .map_err(|e| format!("the mesh answer was not JSON: {e}"))?;
        answer["choices"][0]["message"]["content"]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| "the mesh head answered nothing".to_string())
    }
}
