//! A container's `options:` string: how it splits into words, and what of
//! it a workflow may pass on.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde_json::{json, Map, Value};

/// A line split the way a shell would, quotes and all, without running
/// anything.
pub struct Words;

impl Words {
    #[must_use]
    pub fn split(line: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut word = String::new();
        let mut quote: Option<char> = None;
        let mut any = false;
        for symbol in line.chars() {
            match (quote, symbol) {
                (Some(open), symbol) if symbol == open => quote = None,
                (None, '"' | '\'') => {
                    quote = Some(symbol);
                    any = true;
                }
                (None, symbol) if symbol.is_whitespace() => {
                    if any || !word.is_empty() {
                        out.push(core::mem::take(&mut word));
                        any = false;
                    }
                }
                // Inside quotes, or any other character outside them.
                (_, symbol) => word.push(symbol),
            }
        }
        if any || !word.is_empty() {
            out.push(word);
        }
        out
    }
}

/// The container options a workflow may pass on, as compose keys.
#[derive(Default)]
pub struct Options {
    out: Map<String, Value>,
    health: Map<String, Value>,
    env: Map<String, Value>,
}

impl Options {
    /// Health checks, the user, plain environment and the working
    /// directory. Anything else (`--privileged`, volumes, devices, the
    /// network) is left out and said in the log.
    pub fn compose(options: &str, log: &mut dyn FnMut(&str)) -> Map<String, Value> {
        let mut kept = Options::default();
        let mut words = Words::split(options).into_iter().peekable();
        while let Some(word) = words.next() {
            let (name, value) = match word.split_once('=') {
                Some((name, value)) => (name.to_string(), Some(value.to_string())),
                None => (word, words.next_if(|next| !next.starts_with('-'))),
            };
            if !kept.take(&name, &value.unwrap_or_default()) {
                log(&format!(
                    "Leaving out the container option {name}: LosOS does not pass it on."
                ));
            }
        }
        kept.finish()
    }

    /// Whether the option is one LosOS passes on.
    fn take(&mut self, name: &str, value: &str) -> bool {
        let (health, key, value) = match name {
            "--health-cmd" => (true, "test", json!(["CMD-SHELL", value])),
            "--health-interval" => (true, "interval", json!(value)),
            "--health-timeout" => (true, "timeout", json!(value)),
            "--health-start-period" => (true, "start_period", json!(value)),
            "--health-retries" => (true, "retries", json!(value.parse::<u32>().unwrap_or(3))),
            "--user" | "-u" => (false, "user", json!(value)),
            "--workdir" | "-w" => (false, "working_dir", json!(value)),
            "--env" | "-e" => {
                if let Some((variable, text)) = value.split_once('=') {
                    self.env.insert(variable.to_string(), json!(text));
                }
                return true;
            }
            _ => return false,
        };
        let map = if health {
            &mut self.health
        } else {
            &mut self.out
        };
        map.insert(key.to_string(), value);
        true
    }

    fn finish(mut self) -> Map<String, Value> {
        if self.health.contains_key("test") {
            self.out
                .insert("healthcheck".into(), Value::Object(self.health));
        }
        if !self.env.is_empty() {
            self.out
                .insert("environment".into(), Value::Object(self.env));
        }
        self.out
    }
}

#[cfg(test)]
mod tests;
