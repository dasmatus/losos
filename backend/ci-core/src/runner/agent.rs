//! The agent in every job container, and the script it runs for a step.

use super::sandbox::Exec;
use alloc::format;
use alloc::string::String;
use core::fmt::Write as _;

/// The container's first process. A step is ended with everything it
/// started by signalling every other process in the container (`kill -1`),
/// and `done` ends the agent itself.
pub struct Agent;

impl Agent {
    /// Where the agent's directory is, inside.
    #[must_use]
    pub fn dir() -> &'static str {
        "/github/losos-ci"
    }

    #[must_use]
    pub fn script() -> &'static str {
        r#"# LosOS Mesh CI: runs the steps the runner hands over, one at a time.
d=/github/losos-ci
trap 'exit 0' TERM INT
printf %s "$PATH" > "$d/path.new" && mv "$d/path.new" "$d/path"
nap() { sleep 0.2 2>/dev/null || sleep 1; }
n=1
while [ ! -e "$d/done" ]; do
  s="$d/steps/$n"
  if [ ! -e "$s/ready" ]; then nap; continue; fi
  ( /bin/sh "$s/run.sh" < /dev/null > "$s/log" 2>&1
    printf %s "$?" > "$s/code.new" && mv "$s/code.new" "$s/code" ) &
  pid=$!
  while [ ! -e "$s/code" ]; do
    if [ -e "$s/cancel" ]; then
      kill -TERM -1 2>/dev/null
      i=0
      while [ ! -e "$s/code" ] && [ $i -lt 25 ]; do nap; i=$((i+1)); done
      kill -KILL -1 2>/dev/null
      break
    fi
    nap
  done
  wait "$pid" 2>/dev/null
  [ -e "$s/code" ] || { printf 143 > "$s/code.new" && mv "$s/code.new" "$s/code"; }
  n=$((n+1))
done
"#
    }

    /// `'text'`, for sh.
    fn quote(text: &str) -> String {
        format!("'{}'", text.replace('\'', r"'\''"))
    }

    /// A name sh takes for a variable.
    fn is_variable(name: &str) -> bool {
        name.starts_with(|first: char| first.is_ascii_alphabetic() || first == '_')
            && name
                .chars()
                .all(|each| each.is_ascii_alphanumeric() || each == '_')
    }

    /// The script the agent runs for one step.
    #[must_use]
    pub fn step(exec: &Exec<'_>) -> String {
        let mut script = format!("cd -- {} || exit 1\n", Self::quote(exec.cwd));
        for (name, value) in exec.env {
            if Self::is_variable(name) {
                let _ = writeln!(script, "export {name}={}", Self::quote(value));
            }
        }
        script.push_str("exec");
        for word in exec.argv {
            script.push(' ');
            script.push_str(&Self::quote(word));
        }
        script.push('\n');
        script
    }
}

#[cfg(test)]
mod tests {
    use super::{Agent, Exec};
    use core::time::Duration;

    #[test]
    fn a_step_is_a_script_with_its_env_quoted() {
        let env = [("A".into(), "it's".into()), ("bad name".into(), "x".into())]
            .into_iter()
            .collect();
        let argv = ["bash".into(), "-e".into(), "/x/step 1.sh".into()];
        let script = Agent::step(&Exec {
            argv: &argv,
            env: &env,
            cwd: "/github/workspace",
            timeout: Duration::from_secs(1),
        });
        assert_eq!(
            script,
            "cd -- '/github/workspace' || exit 1\nexport A='it'\\''s'\nexec 'bash' '-e' '/x/step 1.sh'\n"
        );
    }
}
