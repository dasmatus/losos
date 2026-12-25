//! The model's answer as it streams in, one server-sent event a line.

use alloc::format;
use alloc::string::String;

use serde_json::Value;

use super::Reply;

/// Whether more of the answer is to come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Progress {
    More,
    Ended,
}

/// One round's answer, being put together.
#[derive(Debug, Default)]
pub struct ModelStream {
    reply: Reply,
    is_thinking: bool,
}

impl ModelStream {
    /// Take in one line, telling `say` what the model is doing. A line that
    /// is no event of the answer is skipped.
    /// # Errors
    /// When the model failed or called too many tools; the request is over
    /// then.
    pub fn take(&mut self, line: &str, say: &dyn Fn(&str)) -> Result<Progress, String> {
        let Some(data) = line.strip_prefix("data:").map(str::trim) else {
            return Ok(Progress::More);
        };
        if data == "[DONE]" {
            return Ok(Progress::Ended);
        }
        let Ok(chunk) = serde_json::from_str::<Value>(data) else {
            return Ok(Progress::More);
        };
        if let Some(why) = chunk.get("error") {
            return Err(format!("the box's model failed: {why}"));
        }
        if let Some(choice) = chunk["choices"].as_array().and_then(|all| all.first()) {
            self.fold(choice, say)?;
        }
        Ok(Progress::More)
    }

    fn fold(&mut self, choice: &Value, say: &dyn Fn(&str)) -> Result<(), String> {
        let delta = &choice["delta"];
        // The thinking trace: OpenAI's `reasoning_content`, or `reasoning`.
        let thought = delta["reasoning_content"]
            .as_str()
            .or_else(|| delta["reasoning"].as_str())
            .or_else(|| choice["reasoning_content"].as_str());
        if let Some(thought) = thought {
            if !self.is_thinking {
                say("is thinking through it");
                self.is_thinking = true;
            }
            self.reply.thinking.push_str(thought);
        }
        if let Some(words) = delta["content"].as_str() {
            if !self.reply.answer.is_empty() || !words.is_empty() {
                say("is writing");
            }
            self.reply.answer.push_str(words);
        }
        match delta["tool_calls"].as_array() {
            Some(calls) => self.reply.merge_tool_calls(calls),
            None => Ok(()),
        }
    }

    /// What the round came to.
    #[must_use]
    pub fn reply(self) -> Reply {
        self.reply
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;
    use alloc::vec::Vec;
    use core::cell::RefCell;

    #[test]
    fn a_stream_becomes_one_reply() {
        let said = RefCell::new(Vec::new());
        let say = |step: &str| said.borrow_mut().push(step.to_string());
        let mut stream = ModelStream::default();
        for line in [
            ": a comment",
            "data:",
            "data: noise",
            r#"data: {"choices":[]}"#,
            r#"data: {"choices":[{"delta":{"reasoning":"hm","content":""}}]}"#,
            r#"data: {"choices":[{"delta":{"reasoning_content":"m"}}]}"#,
            r#"data: {"choices":[{"delta":{"content":"at"}}]}"#,
            r#"data: {"choices":[{"delta":{"content":" noon","tool_calls":[{"id":"a"}]}}]}"#,
        ] {
            assert_eq!(stream.take(line, &say), Ok(Progress::More), "{line}");
        }
        assert_eq!(stream.take("data: [DONE]", &say), Ok(Progress::Ended));
        let reply = stream.reply();
        assert_eq!((&*reply.thinking, &*reply.answer), ("hmm", "at noon"));
        assert_eq!(reply.tool_calls[0].id, "a");
        assert_eq!(
            *said.borrow(),
            ["is thinking through it", "is writing", "is writing"]
        );
    }

    #[test]
    fn a_failure_and_too_many_tools_end_the_request() {
        let mut stream = ModelStream::default();
        let failed = stream.take(r#"data: {"error":"no memory"}"#, &|_| {});
        assert_eq!(failed, Err("the box's model failed: \"no memory\"".into()));
        let many = r#"data: {"choices":[{"delta":{"tool_calls":[{"index":1000000}]}}]}"#;
        let refused = stream.take(many, &|_| {}).unwrap_err();
        assert!(refused.contains("too many tools"), "{refused}");
    }
}
