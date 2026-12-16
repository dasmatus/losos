//! The mesh's head, the fallback a turn asks when the box cannot answer: an
//! OpenAI-compatible endpoint the edge runs for a model group, never a
//! hosted service.

use serde_json::{json, Value};

/// One turn on an OpenAI-compatible endpoint (the mesh's llama.cpp head
/// answers `/chat/completions`), non-streaming.
pub(super) fn mesh_turn(url: &str, model: &str, prompt: &str) -> Result<String, String> {
    let url = url.trim_end_matches('/');
    let call = json!({
        "model": model,
        "stream": false,
        "messages": [
            { "role": "system", "content": "You are LosOS Tag. Answer from the material alone." },
            { "role": "user", "content": prompt },
        ],
    });
    let out = std::process::Command::new(CURL)
        .arg("-fsS")
        .arg("--max-time")
        .arg("1700")
        .arg("-X")
        .arg("POST")
        .arg("-H")
        .arg("Content-Type: application/json")
        .arg("-d")
        .arg(serde_json::to_string(&call).unwrap_or_default())
        .arg(format!("{url}/chat/completions"))
        .output()
        .map_err(|e| format!("the mesh head did not answer: {e}"))?;
    let answer: Value = serde_json::from_slice(&out.stdout)
        .map_err(|e| format!("the mesh answer was not JSON: {e}"))?;
    answer["choices"][0]["message"]["content"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| "the mesh head answered nothing".to_string())
}

const CURL: &str = "curl";
