//! Asking `git credential` for a sign-in, so any git helper (`losos
//! repos credential` among them) signs speedrun in too.

use std::fmt::Write as _;
use std::io::Write;
use std::process::{Command, Stdio};

/// A user name and a password or token.
pub(super) type SignIn = (String, String);

/// What to tell or ask git's credential helpers.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Credential {
    Fill,
    Approve,
    Reject,
}

impl Credential {
    fn action(self) -> &'static str {
        match self {
            Credential::Fill => "fill",
            Credential::Approve => "approve",
            Credential::Reject => "reject",
        }
    }

    /// Run the action for `url`; `Fill` answers with a sign-in.
    pub(super) fn run(self, url: &str, sign_in: Option<&SignIn>) -> Option<SignIn> {
        let mut input = format!("url={url}\n");
        if let Some((user, pass)) = sign_in {
            let _ = write!(input, "username={user}\npassword={pass}\n");
        }
        input.push('\n');
        let mut child = Command::new("git")
            .args(["credential", self.action()])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .ok()?;
        child.stdin.take()?.write_all(input.as_bytes()).ok()?;
        let out = child.wait_with_output().ok()?;
        if self != Credential::Fill || !out.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let field = |key: &str| {
            text.lines()
                .find_map(|l| l.strip_prefix(key))
                .map(str::to_string)
        };
        Some((field("username=").unwrap_or_default(), field("password=")?))
    }
}
