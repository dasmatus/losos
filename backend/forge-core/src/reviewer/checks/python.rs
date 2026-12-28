//! What goes wrong in a line of Python.

use alloc::format;
use alloc::string::String;

use super::{Code, Lead};

/// The checks for Python.
pub(super) struct Python;

impl Python {
    /// `def f(x=[])`: one list for every call.
    pub(super) fn mutable_default(number: u32, text: &str) -> Option<Lead> {
        let code = Code::part(text, "Python").trim_start();
        if !(code.starts_with("def ") || code.starts_with("async def ")) {
            return None;
        }
        let squeezed: String = code.chars().filter(|c| !c.is_whitespace()).collect();
        let hit = ["=[]", "={}", "=set()", "=list()", "=dict()"]
            .iter()
            .find(|k| squeezed.contains(*k))?;
        Some(Lead::new(
            number,
            "mutable-default",
            format!(
                "The default `{}` is made once, when the function is defined, so every call that leaves it out shares the same object and sees what earlier calls put in it. Default to `None` and make a new one inside the function.",
                hit.trim_start_matches('=')
            ),
        ))
    }

    /// A shell command line put together from values in Python.
    pub(super) fn shell_command(number: u32, text: &str) -> Option<Lead> {
        let code = Code::part(text, "Python");
        let formatted = (code.contains("f\"") || code.contains("f'"))
            && Code::has_placeholder(code, '{', '}')
            || code.contains(".format(")
            || code.contains("\" % ")
            || Code::concatenated(code);
        let shell = code.contains("os.system(")
            || code.contains("os.popen(")
            || (code.contains("subprocess.") && code.contains("shell=True"));
        (shell && formatted).then(|| {
        Lead::new(
            number,
            "shell-injection",
            "The command line is built from a value and run by a shell, so a `;` or a space in the value runs something else. Pass the program and its arguments as a list without `shell=True`.",
        )
    })
    }
}
