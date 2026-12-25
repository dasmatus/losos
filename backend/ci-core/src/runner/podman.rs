//! What Podman and Mesh CI's pm plugin print about a container.

use alloc::format;
use alloc::string::String;
use serde_json::{Map, Value};

/// A container's log and state, as text to read.
pub struct Podman;

impl Podman {
    /// Lines out of a container's k8s-file log: `<time> <stream> <P|F>
    /// <text>`, where P is part of a line that goes on in the next.
    pub fn k8s_lines(raw: &str, partial: &mut String, out: &mut dyn FnMut(&str)) {
        for line in raw.lines() {
            let mut parts = line.splitn(4, ' ').skip(2);
            let tag = parts.next();
            partial.push_str(parts.next().unwrap_or(""));
            if tag != Some("P") {
                out(partial);
                partial.clear();
            }
        }
    }

    /// Podman's own chatter that says nothing to a workflow's author: the
    /// IDs of the containers it made.
    #[must_use]
    pub fn noise(line: &str) -> bool {
        line.len() == 64 && line.bytes().all(|byte| byte.is_ascii_hexdigit())
    }

    /// The exit code in a state such as `exited 1`; -1 when it is no number.
    #[must_use]
    pub fn exit_code(state: &str) -> Option<i32> {
        let code = state.strip_prefix("exited ")?;
        let code = code.split_whitespace().next().unwrap_or("-1");
        Some(code.parse().unwrap_or(-1))
    }

    /// The state in what the plugin printed: its last line.
    #[must_use]
    pub fn last_line(printed: &str) -> &str {
        printed.lines().last().unwrap_or("")
    }

    /// Whether the container ran and ended.
    #[must_use]
    pub fn exited(state: &str) -> bool {
        state.starts_with("exited")
    }

    /// Whether the container is known not to run. An empty state says
    /// nothing: the plugin could not be asked.
    #[must_use]
    pub fn down(state: &str) -> bool {
        !state.is_empty() && !state.starts_with("running")
    }

    /// Why `pm container <request>` failed: the last line it complained in.
    #[must_use]
    pub fn failure(request: &str, complaint: &str) -> String {
        let why = complaint.trim().lines().last().unwrap_or("failed");
        format!("pm container {request}: {why}")
    }

    /// Whether a state such as `running healthy` says healthy.
    #[must_use]
    pub fn healthy(state: &str) -> bool {
        state.split_whitespace().last() == Some("healthy")
    }

    /// The services whose options hold a health check: GitHub waits for
    /// those before the first step.
    pub fn health_checked(services: &Map<String, Value>) -> impl Iterator<Item = &String> {
        services
            .iter()
            .filter(|(_, service)| {
                service
                    .get("options")
                    .and_then(Value::as_str)
                    .is_some_and(|options| options.contains("--health-cmd"))
            })
            .map(|(name, _)| name)
    }
}

#[cfg(test)]
mod tests {
    use super::Podman;
    use alloc::string::{String, ToString};
    use alloc::vec::Vec;

    #[test]
    fn k8s_file_lines_join_their_parts() {
        let mut got = Vec::new();
        let mut partial = String::new();
        Podman::k8s_lines(
            "2026-10-21T10:00:00Z stdout P hel\n2026-10-21T10:00:00Z stdout F lo\n2026-10-21T10:00:01Z stderr F two words",
            &mut partial,
            &mut |line| got.push(line.to_string()),
        );
        assert_eq!(got, ["hello", "two words"]);
        assert!(Podman::noise(&"a".repeat(64)));
        assert!(!Podman::noise("Pulling postgres:16"));
    }

    #[test]
    fn states_say_how_a_container_ended() {
        assert_eq!(Podman::exit_code("exited 3"), Some(3));
        assert_eq!(Podman::exit_code("exited "), Some(-1));
        assert_eq!(Podman::exit_code("running healthy"), None);
        assert!(Podman::healthy("running healthy"));
        assert!(!Podman::healthy("running starting"));
        assert!(Podman::exited("exited 0") && !Podman::exited("running"));
        assert!(Podman::down("exited 0") && Podman::down("created"));
        assert!(!Podman::down("running healthy") && !Podman::down(""));
        assert_eq!(Podman::last_line("a warning\nrunning"), "running");
        assert_eq!(Podman::last_line(""), "");
    }

    #[test]
    fn a_failure_is_the_last_line_of_the_complaint() {
        assert_eq!(
            Podman::failure("up", "pulling\nno such image\n"),
            "pm container up: no such image"
        );
        assert_eq!(Podman::failure("", " \n"), "pm container : failed");
    }
}
