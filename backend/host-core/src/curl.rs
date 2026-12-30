//! curl, with the status on a last line of its own.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use anyhow::Context;

/// What the requests share.
#[derive(Debug, Clone, Copy)]
pub struct Curl;

impl Curl {
    /// Quiet but for errors, at most `max_bytes` of answer, and the status
    /// after the body.
    #[must_use]
    pub fn common(max_bytes: u64) -> Vec<String> {
        [
            "--silent",
            "--show-error",
            "--max-filesize",
            &max_bytes.to_string(),
            "--write-out",
            "\n%{http_code}",
        ]
        .map(ToString::to_string)
        .to_vec()
    }

    /// A quick question to an edge at `url`: no redirects and `secs` to
    /// answer.
    #[must_use]
    pub fn probe(url: &str, secs: u64) -> Vec<String> {
        [
            "--silent",
            "--show-error",
            "--fail",
            "--max-time",
            &secs.to_string(),
            "--max-redirs",
            "0",
            url,
        ]
        .map(ToString::to_string)
        .to_vec()
    }

    /// A GraphQL request to LosOS Repos: the token's header read from a file,
    /// never an argument, and the body from stdin.
    #[must_use]
    pub fn repos(url: &str, header_file: &str, max_bytes: u64) -> Vec<String> {
        let mut args = Self::common(max_bytes);
        args.extend(
            [
                "--max-time",
                "20",
                "--header",
                "Accept: application/json",
                "--header",
                &format!("@{header_file}"),
                "--header",
                "Content-Type: application/json",
                "--data-binary",
                "@-",
                &format!("{url}/api/graphql"),
            ]
            .map(ToString::to_string),
        );
        args
    }

    /// The status and the body of what curl printed.
    ///
    /// # Errors
    /// When there is no status line, or it is not a number.
    pub fn answer(text: &str) -> anyhow::Result<(u16, &str)> {
        let (body, code) = text
            .rsplit_once('\n')
            .context("curl returned no status line")?;
        let status = code
            .trim()
            .parse()
            .context("curl returned a status that is not a number")?;
        Ok((status, body))
    }

    /// The same, where an answer without a status is one of status 0.
    #[must_use]
    pub fn any_answer(text: &str) -> (u16, String) {
        let (body, code) = text.rsplit_once('\n').unwrap_or(("", text));
        (code.trim().parse().unwrap_or(0), body.to_string())
    }
}
