//! The contexts and the environment a job's steps start from.

use super::sandbox::Inside;
use crate::expr::{Loose, Scope};
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use losos_states::State;
use serde_json::{json, Map, Value};

/// A job's payload on the box that runs it.
#[derive(Clone, Copy)]
pub struct Contexts<'a> {
    pub payload: &'a Value,
    /// The box's name, `runner.name`.
    pub runner_name: &'a str,
    pub inside: &'a Inside,
}

impl Contexts<'_> {
    /// Every context but `env` and `steps`, which change per step.
    #[must_use]
    pub fn base(&self, failed: bool) -> Map<String, Value> {
        let mut contexts = self
            .payload
            .get("contexts")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        contexts.insert(
            "runner".into(),
            json!({
                "name": self.runner_name,
                "os": "Linux",
                "arch": "X64",
                "temp": self.inside.temp,
                "tool_cache": format!("{}/toolcache", self.inside.home),
                "debug": "",
                "environment": "self-hosted",
            }),
        );
        contexts.insert("job".into(), Self::job(failed));
        contexts
    }

    /// The `job` context.
    #[must_use]
    pub fn job(failed: bool) -> Value {
        json!({
            "status": if failed { State::Failure } else { State::Success },
            "container": { "id": "", "network": "" },
            "services": {},
        })
    }

    /// The `github` context, null when the payload has none.
    #[must_use]
    pub fn github(&self) -> Value {
        self.payload
            .pointer("/contexts/github")
            .cloned()
            .unwrap_or(Value::Null)
    }

    /// The `github` keys a step also gets as `GITHUB_<KEY>`.
    fn github_keys() -> [&'static str; 20] {
        [
            "event_name",
            "sha",
            "ref",
            "ref_name",
            "ref_type",
            "head_ref",
            "base_ref",
            "repository",
            "repository_owner",
            "run_id",
            "run_number",
            "run_attempt",
            "actor",
            "triggering_actor",
            "workflow",
            "workflow_ref",
            "job",
            "server_url",
            "api_url",
            "graphql_url",
        ]
    }

    /// The variables every step gets, GitHub's `GITHUB_*` and `RUNNER_*`.
    #[must_use]
    pub fn default_env(&self) -> BTreeMap<String, String> {
        let inside = self.inside;
        let toolcache = format!("{}/toolcache", inside.home);
        let event = format!("{}/_event.json", inside.temp);
        let mut env: BTreeMap<String, String> = [
            ("CI", "true"),
            ("GITHUB_ACTIONS", "true"),
            ("LOSOS_CI", "true"),
            ("HOME", &inside.home),
            ("GITHUB_WORKSPACE", &inside.workspace),
            ("GITHUB_EVENT_PATH", &event),
            ("RUNNER_OS", "Linux"),
            ("RUNNER_ARCH", "X64"),
            ("RUNNER_NAME", self.runner_name),
            ("RUNNER_TEMP", &inside.temp),
            ("RUNNER_TOOL_CACHE", &toolcache),
            ("RUNNER_WORKSPACE", &inside.workspace),
        ]
        .into_iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();
        let github = self.github();
        for key in Self::github_keys() {
            env.insert(
                format!("GITHUB_{}", key.to_ascii_uppercase()),
                github.get(key).map_or_default(Loose::to_text),
            );
        }
        env
    }

    /// The payload's `env`, the workflow's and the job's, added to `env`.
    /// Answers what is wrong with the ones that do not evaluate.
    pub fn add_job_env(
        &self,
        env: &mut BTreeMap<String, String>,
        scope: &Scope<'_>,
    ) -> Vec<String> {
        let mut wrong = Vec::new();
        let declared = self.payload.get("env").and_then(Value::as_object);
        for (name, value) in declared.into_iter().flatten() {
            match scope.interpolate_value(value) {
                Ok(value) => {
                    env.insert(name.clone(), Loose::to_text(&value));
                }
                Err(why) => wrong.push(format!("env.{name}: {why}")),
            }
        }
        wrong
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_finds_github_s_variables() {
        let payload = json!({
            "env": { "WHO": "${{ github.repository }}", "BAD": "${{ nope(" },
            "contexts": { "github": { "sha": "abc", "repository": "matus/site", "run_id": 7 } },
        });
        let contexts = Contexts {
            payload: &payload,
            runner_name: "box-1",
            inside: &Inside::container(),
        };
        let mut env = contexts.default_env();
        assert_eq!(env.len(), 32);
        assert_eq!(env["GITHUB_SHA"], "abc");
        assert_eq!(env["GITHUB_RUN_ID"], "7");
        assert_eq!(env["GITHUB_HEAD_REF"], "");
        assert_eq!(env["GITHUB_EVENT_PATH"], "/github/runner_temp/_event.json");
        assert_eq!(env["RUNNER_TOOL_CACHE"], "/github/home/toolcache");
        let base = contexts.base(true);
        assert_eq!(base["job"]["status"], "failure");
        assert_eq!(base["runner"]["name"], "box-1");
        let wrong = contexts.add_job_env(&mut env, &Scope::new(&base));
        assert_eq!(env["WHO"], "matus/site");
        assert_eq!(wrong.len(), 1);
        assert!(wrong[0].starts_with("env.BAD: "), "{wrong:?}");
    }
}
