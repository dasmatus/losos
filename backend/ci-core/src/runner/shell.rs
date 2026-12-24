//! The shell a `run:` script goes through.

use super::options::Words;
use crate::expr::{Loose, Scope};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use serde_json::Value;

/// A command line with `{0}` for the script, and the script's extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shell<'a> {
    template: &'a str,
    pub extension: &'static str,
}

impl<'a> Shell<'a> {
    /// The `shell` the step asks for, else the job's default.
    #[must_use]
    pub fn asked(step: &Value, defaults: &Value, scope: &Scope<'_>) -> String {
        step.get("shell")
            .or_else(|| defaults.pointer("/run/shell"))
            .map_or_default(|value| {
                scope
                    .interpolate(&Loose::to_text(value))
                    .unwrap_or_default()
            })
    }

    /// # Errors
    /// When LosOS runners have no such shell.
    pub fn named(shell: &'a str) -> Result<Shell<'a>, String> {
        let (template, extension) = match shell.trim() {
            "" | "bash" => ("bash --noprofile --norc -eo pipefail {0}", "sh"),
            "sh" => ("sh -e {0}", "sh"),
            "python" => ("python {0}", "py"),
            "pwsh" | "powershell" | "cmd" => {
                return Err(format!("The {shell} shell is not on LosOS runners."));
            }
            custom if custom.contains("{0}") => (custom, "sh"),
            other => {
                return Err(format!(
                    "{other}: a custom shell names its script with {{0}}"
                ));
            }
        };
        Ok(Shell {
            template,
            extension,
        })
    }

    /// The program and arguments that run the script at `script`.
    #[must_use]
    pub fn argv(&self, script: &str) -> Vec<String> {
        Words::split(self.template)
            .into_iter()
            .map(|word| word.replace("{0}", script))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::Shell;

    #[test]
    fn a_shell_is_one_of_ours_or_names_its_script() {
        let bash = Shell::named("").unwrap();
        assert_eq!(bash.extension, "sh");
        assert_eq!(
            bash.argv("/x/a b.sh"),
            [
                "bash",
                "--noprofile",
                "--norc",
                "-eo",
                "pipefail",
                "/x/a b.sh"
            ]
        );
        assert_eq!(Shell::named("python").unwrap().extension, "py");
        assert_eq!(
            Shell::named(" perl -w {0}").unwrap().argv("/x"),
            ["perl", "-w", "/x"]
        );
        assert_eq!(
            Shell::named("pwsh").unwrap_err(),
            "The pwsh shell is not on LosOS runners."
        );
        assert_eq!(
            Shell::named("perl").unwrap_err(),
            "perl: a custom shell names its script with {0}"
        );
    }
}
