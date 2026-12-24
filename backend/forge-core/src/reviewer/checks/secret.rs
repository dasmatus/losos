//! A key or password written into the code.

use alloc::format;

use super::Lead;

/// The check for written-in secrets.
pub(super) struct Secret;

impl Secret {
    /// A key or password written into the code.
    pub(super) fn check(number: u32, text: &str) -> Option<Lead> {
        let prefixes = [
            ("AKIA", 16, "an AWS access key"),
            ("ghp_", 36, "a GitHub token"),
            ("github_pat_", 40, "a GitHub token"),
            ("glpat-", 20, "a GitLab token"),
            ("sk_live_", 20, "a live Stripe key"),
            ("xoxb-", 20, "a Slack token"),
            ("xoxp-", 20, "a Slack token"),
        ];
        for (prefix, len, what) in prefixes {
            if let Some(at) = text.find(prefix) {
                let rest = &text[at + prefix.len()..];
                let body = rest
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
                    .count();
                if body >= len {
                    return Some(Lead::new(
                        number,
                        "secret",
                        format!(
                            "This looks like {what} written into the code. Anyone who can read the repository can use it: take it out, revoke it, and read it from the environment or a secret file instead."
                        ),
                    ));
                }
            }
        }
        if text.contains("-----BEGIN") && text.contains("PRIVATE KEY-----") {
            return Some(Lead::new(
                number,
                "secret",
                "A private key is written into the code. Anyone who can read the repository has it: take it out, make a new key, and load it from a file that is not committed.",
            ));
        }
        None
    }
}
