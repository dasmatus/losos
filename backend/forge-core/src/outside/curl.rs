//! curl's arguments for one question, and what its output says.

use super::{Answer, Ask, Limit};
use crate::import::{Site, Token};
use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// One run of curl.
pub struct Curl;

impl Curl {
    /// What stands before the status curl writes after the body.
    const fn mark() -> &'static str {
        "\n<<losos-outside>>"
    }

    /// Everything curl is told for `ask`: http and https only, and https
    /// alone for what a token may go with, redirects too, and within the
    /// limits. No cookie and no referrer goes along.
    #[must_use]
    pub fn arguments(ask: &Ask) -> Vec<String> {
        let schemes = match ask {
            Ask::Picture { .. } => "=http,https",
            _ => "=https",
        };
        let mut out: Vec<String> = [
            "--silent",
            "--show-error",
            "--proto",
            schemes,
            "--proto-redir",
            schemes,
            "--location",
            "--max-redirs",
            "5",
            "--compressed",
            "--connect-timeout",
            "10",
            "--max-time",
            &Limit::Seconds.value().to_string(),
            "--max-filesize",
            &Limit::Bytes.value().to_string(),
            "--user-agent",
            "LosOS Repos",
            "--write-out",
            &format!("{}%{{http_code}}", Self::mark()),
        ]
        .into_iter()
        .map(ToOwned::to_owned)
        .collect();
        let (accept, url) = match ask {
            Ask::Picture { url } => (
                "image/avif, image/webp, image/png, image/*;q=0.8",
                url.clone(),
            ),
            Ask::Page { source, path, .. } => (
                match source.site() {
                    Site::Github => "application/vnd.github+json",
                    Site::Git => "*/*",
                    _ => "application/json",
                },
                source.api(path),
            ),
            Ask::Code { source, .. } => ("*/*", source.clone_url()),
        };
        // The token comes on stdin: arguments are for everyone to read.
        out.push("--config".to_owned());
        out.push("-".to_owned());
        out.push("--header".to_owned());
        out.push(format!("Accept: {accept}"));
        out.push("--".to_owned());
        out.push(url);
        out
    }

    /// The settings curl reads from its stdin. It sends the token to the
    /// site it was asked about, not to where that may redirect.
    #[must_use]
    pub fn settings(ask: &Ask) -> String {
        match ask {
            Ask::Page {
                source,
                token: Some(token),
                ..
            } => Token::setting(source, token),
            _ => String::new(),
        }
    }

    /// The answer in what curl wrote and how it ended.
    #[must_use]
    pub fn answer(code: i32, stdout: &[u8], stderr: &str) -> Answer {
        if code != 0 {
            let line = stderr.lines().last().unwrap_or("").trim();
            let why: String = line.chars().take(200).collect();
            return Answer::failed(format!("curl ended with {code}: {why}"));
        }
        let mark = Self::mark().as_bytes();
        let at = stdout.windows(mark.len()).rposition(|part| part == mark);
        let Some(at) = at else {
            return Answer::failed("curl said nothing of how it went".into());
        };
        let status = core::str::from_utf8(&stdout[at + mark.len()..]).ok();
        Answer::of(
            status
                .and_then(|text| text.trim().parse().ok())
                .unwrap_or(0),
            stdout[..at].to_vec(),
        )
    }
}

#[cfg(test)]
mod tests;
