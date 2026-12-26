//! What the edge's `/t3code/env` takes and answers.

use serde::{Deserialize, Serialize};

/// What the four routes take, in `camelCase` as the page writes them.
#[derive(Deserialize, losos_fields::Fields)]
#[serde(rename_all = "camelCase")]
#[fields(get)]
pub(super) struct Body {
    command: Option<String>,
    args: Option<Vec<String>>,
    cwd: Option<String>,
    timeout_secs: Option<u32>,
    path: Option<String>,
    offset: Option<u64>,
    limit: Option<u32>,
    content: Option<String>,
    create_dirs: Option<bool>,
    #[serde(rename = "box")]
    host: Option<String>,
    key: Option<String>,
}

/// What the edge's `/t3code/env` answers.
#[derive(Deserialize, losos_fields::Fields)]
#[fields(parts)]
pub(super) struct Reply {
    #[serde(rename = "box")]
    host: String,
    answer: ReplyAnswer,
}

/// The operation the edge ran, or its refusal.
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub(super) enum ReplyAnswer {
    Exec {
        exit_code: Option<i32>,
        signal: Option<i32>,
        stdout: String,
        stderr: String,
        timed_out: bool,
        truncated: bool,
    },
    ReadFile {
        content: String,
        size: u64,
        offset: u64,
        truncated: bool,
    },
    WriteFile {
        bytes: usize,
    },
    ListDir {
        entries: Vec<Entry>,
        truncated: bool,
    },
    Error {
        message: String,
    },
}

/// One entry a directory listing returned.
#[derive(Deserialize, Serialize)]
pub(super) struct Entry {
    name: String,
    kind: String,
    size: u64,
}
