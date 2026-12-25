//! What an ask is, what the model is told, and how its answer is read.
//! Plain functions, so the host build tests them without a model.

use alloc::string::{String, ToString};
use alloc::{format, vec::Vec};
use losos_ai_guard::Mode;
pub use prompt::Prompt;
use serde::{Deserialize, Serialize};
use serde_json::Value;

mod prompt;
mod state;
pub use state::{Kept, State};

/// The longest question, in characters.
pub const MAX_QUESTION_CHARS: usize = 2000;
/// Sources one ask may carry.
pub const MAX_SOURCES: usize = 8;
/// What the model reads of the sources together, in characters. Code and
/// prose run three to four characters a token, so this is some 2,500
/// tokens: a few minutes of reading on two cores with no GPU, the worst
/// box LosOS runs on, and room in the smallest context beside the answer.
pub const MAX_SOURCE_CHARS: usize = 9000;
/// The longest answer, in tokens. A few sentences or a short list.
pub const MAX_ANSWER_TOKENS: u32 = 700;
/// The languages the admin page speaks.
const LANGS: [(&str, &str); 3] = [("en", "English"), ("sk", "Slovak"), ("de", "German")];

/// Something the person chose to show the model: a file, a note, a mail
/// thread. The page read it with the person's own session.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Source {
    title: String,
    text: String,
}

/// One question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(cut, context))]
pub struct Ask {
    question: String,
    sources: Vec<Source>,
    lang: String,
    /// Some of the sources did not fit and were cut.
    cut: bool,
    /// Where the ask came from: `"office"` is Ask AI in LosOS Office;
    /// anything else is the experimental Ask AI in the other apps.
    #[serde(default)]
    context: String,
}

/// The sentence a refusal carries.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(names(reason), get)]
pub struct Invalid(String);

fn invalid<T>(why: &str) -> Result<T, Invalid> {
    Err(Invalid(why.to_string()))
}

/// `POST /api/assistant/asks`: `{"question", "sources": [{"title", "text"}], "lang"?}`.
///
/// # Errors
/// What is wrong with the body.
pub fn parse_ask(doc: &Value) -> Result<Ask, Invalid> {
    let question = doc
        .get("question")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if question.is_empty() {
        return invalid("ask a question");
    }
    if question.chars().count() > MAX_QUESTION_CHARS {
        return invalid("a question is at most 2000 characters");
    }
    let list = match doc.get("sources") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(list)) => list.clone(),
        Some(_) => return invalid("sources is a list"),
    };
    if list.len() > MAX_SOURCES {
        return invalid("one question reads at most 8 things");
    }
    let mut left = MAX_SOURCE_CHARS;
    let mut cut = false;
    let mut sources = Vec::with_capacity(list.len());
    for item in &list {
        let title: String = item
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or("")
            .chars()
            .filter(|c| !c.is_control())
            .take(200)
            .collect();
        let Some(text) = item.get("text").and_then(Value::as_str) else {
            return invalid("each source has a text");
        };
        let total = text.chars().count();
        let kept: String = text.chars().take(left).collect();
        if kept.chars().count() < total {
            cut = true;
        }
        left -= kept.chars().count();
        sources.push(Source {
            title: if title.trim().is_empty() {
                "Untitled".into()
            } else {
                title.trim().to_string()
            },
            text: kept,
        });
    }
    let lang = doc.get("lang").and_then(Value::as_str).unwrap_or("en");
    let lang = LANGS
        .iter()
        .find(|(code, _)| *code == lang)
        .map_or("en", |(code, _)| code)
        .to_string();
    let context = doc
        .get("context")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    Ok(Ask {
        question,
        sources,
        lang,
        cut,
        context,
    })
}

impl Ask {
    /// The streamed body of Ollama's `/api/chat`, reasoning first or not.
    #[must_use]
    pub fn chat(&self, model: &str, context: u32, mode: Mode) -> Value {
        let system = Prompt::system_prompt(&self.lang);
        mode.chat(
            model,
            context,
            MAX_ANSWER_TOKENS,
            &system,
            &Prompt::user_message(self),
        )
    }
}

/// Whether Ollama's model list holds `wanted` (a name without a tag is its
/// `latest`).
#[must_use]
pub fn has_model(tags: &Value, wanted: &str) -> bool {
    let full = |n: &str| {
        if n.contains(':') {
            n.to_string()
        } else {
            format!("{n}:latest")
        }
    };
    let wanted = full(wanted);
    tags["models"].as_array().is_some_and(|list| {
        list.iter()
            .filter_map(|m| m["name"].as_str().or_else(|| m["model"].as_str()))
            .any(|n| full(n) == wanted)
    })
}

/// An id the page may send back: what [`new_id`] makes.
#[must_use]
pub fn valid_id(id: &str) -> bool {
    id.len() == 24 && id.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Whether a model URL really points at this box: the host is `localhost`,
/// a `127.0.0.0/8` address, or `[::1]`. A prefix test would also accept
/// `localhost.example.com` and `127.0.0.1.evil.com`, which can resolve
/// anywhere, and the material must never leave the box.
#[must_use]
pub fn loopback_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("http://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit('@').next().unwrap_or(authority);
    let host = if let Some(v6) = host_port.strip_prefix('[') {
        v6.split(']').next().unwrap_or("")
    } else {
        host_port.split(':').next().unwrap_or("")
    };
    if host == "localhost" || host == "::1" {
        return true;
    }
    host.parse::<core::net::Ipv4Addr>()
        .is_ok_and(|ip| ip.is_loopback())
}

#[cfg(test)]
mod tests;
