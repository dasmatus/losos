//! `uses: losos-project/pm@<ref>`: what the step asks pm for, and what it
//! may. The recipe must be signed by one of the keys the step trusts.

use crate::expr::Loose;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use serde_json::{Map, Value};

/// The step's `with`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// `build` or `explain`.
    pub command: String,
    /// The recipe, relative to the workspace.
    pub recipe: String,
    pub permissive: bool,
    /// Public keys, as hex.
    pub trust: Vec<String>,
}

impl Request {
    #[must_use]
    pub fn of(with: &Map<String, Value>) -> Request {
        let get = |key: &str| with.get(key).map_or_default(Loose::to_text);
        let command = get("command");
        Request {
            command: if command.is_empty() {
                "build".to_string()
            } else {
                command
            },
            recipe: get("recipe"),
            permissive: get("permissive") == "true",
            trust: get("trust")
                .split(|symbol: char| symbol.is_whitespace() || symbol == ',')
                .filter(|key| !key.is_empty())
                .map(str::to_string)
                .collect(),
        }
    }

    /// # Errors
    /// When the command is another one or the recipe leaves the workspace.
    pub fn check(&self) -> Result<(), String> {
        if !matches!(self.command.as_str(), "build" | "explain") {
            return Err(format!("command is build or explain, not {}", self.command));
        }
        let mut parts = self.recipe.split('/');
        // An absolute path starts with an empty part, so does an empty one.
        let starts_inside = parts
            .next()
            .is_some_and(|first| !matches!(first, "" | "." | ".."));
        if !starts_inside || parts.any(|part| part == "..") {
            return Err("recipe is a path inside the workspace".to_string());
        }
        Ok(())
    }

    /// pm's arguments for it. Its own plugins stay out of a job's build.
    #[must_use]
    pub fn arguments(&self) -> Vec<&str> {
        let mut arguments = vec!["--no-plugins", &self.command, &self.recipe];
        if self.permissive {
            arguments.push("--permissive");
        }
        arguments
    }

    /// A trusted key as pm names its file.
    /// # Errors
    /// When it is not 64 hex digits.
    pub fn public_key(key: &str) -> Result<String, String> {
        let key = key.trim().to_ascii_lowercase();
        if key.len() != 64 || !key.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(format!("{key} is not a public key: 64 hex digits"));
        }
        Ok(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn request(with: &Value) -> Request {
        Request::of(with.as_object().unwrap())
    }

    #[test]
    fn recipes_stay_in_the_workspace_and_keys_are_hex() {
        for bad in ["", "../etc/x.rhai", "/etc/x.rhai", "./x.rhai", "a/../../x"] {
            assert_eq!(
                request(&json!({ "recipe": bad })).check().unwrap_err(),
                "recipe is a path inside the workspace",
                "{bad}"
            );
        }
        assert!(request(&json!({ "recipe": "pkg/build.rhai" }))
            .check()
            .is_ok());
        assert!(
            request(&json!({ "recipe": "x.rhai", "command": "install" }))
                .check()
                .is_err()
        );
        assert!(Request::public_key("zz").is_err());
        let key = "AB".repeat(32);
        assert_eq!(Request::public_key(&key).unwrap(), "ab".repeat(32));
    }

    #[test]
    fn keys_come_one_a_line_or_with_commas() {
        let asked = request(&json!({ "trust": "aa, bb\ncc", "permissive": true }));
        assert_eq!(asked.trust, ["aa", "bb", "cc"]);
        assert!(asked.permissive);
        assert_eq!(asked.command, "build");
        assert_eq!(
            asked.arguments(),
            ["--no-plugins", "build", "", "--permissive"]
        );
        let explain = request(&json!({ "command": "explain", "recipe": "x.rhai" }));
        assert_eq!(explain.arguments(), ["--no-plugins", "explain", "x.rhai"]);
    }
}
