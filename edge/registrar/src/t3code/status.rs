//! What a listed box may know: T3's own state on the edge, and its share.

use std::path::Path;

use serde::{Deserialize, Serialize};
use tokio::io::AsyncReadExt as _;

/// How much of the status file is read.
#[derive(Debug, Clone, Copy)]
#[repr(u64)]
enum Most {
    Bytes = 4096,
}

/// Where T3 on the edge stands.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum State {
    /// It boots, or nothing has been written yet.
    #[default]
    Starting,
    /// A code waits for a person.
    Waiting,
    Connected,
    /// It stopped and does not come back by itself.
    Failed,
}

/// The file the edge module writes: `{"state":"waiting","code":"ABCD-EFGH"}`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct T3 {
    state: State,
    #[serde(default)]
    code: Option<String>,
}

impl T3 {
    /// A file that is missing, large, a link or not this document says
    /// nothing: T3 is starting.
    async fn read(path: Option<&Path>) -> Self {
        let Some(path) = path else {
            return Self::default();
        };
        let text = Self::text(path).await.unwrap_or_default();
        serde_json::from_slice(&text)
            .map(Self::checked)
            .unwrap_or_default()
    }

    async fn text(path: &Path) -> std::io::Result<Vec<u8>> {
        let mut text = Vec::new();
        if tokio::fs::symlink_metadata(path).await?.is_file() {
            let file = tokio::fs::File::open(path).await?;
            file.take(Most::Bytes as u64).read_to_end(&mut text).await?;
        }
        Ok(text)
    }

    /// Only a code of the known shape is passed on, and only while T3 waits
    /// for it: what T3 prints is not trusted.
    fn checked(self) -> Self {
        let fits = |code: &String| {
            let known = |byte: u8| byte.is_ascii_uppercase() || byte.is_ascii_digit();
            let group = |part: &str| part.len() == 4 && part.bytes().all(known);
            code.split_once('-')
                .is_some_and(|(first, second)| group(first) && group(second))
        };
        let waits = self.state == State::Waiting;
        Self {
            state: self.state,
            code: self.code.filter(fits).filter(|_| waits),
        }
    }
}

/// How much of the work one box does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Share {
    load: Option<u32>,
    load_age_seconds: Option<u64>,
    sessions: u32,
}

impl Share {
    /// `load` with its age in seconds, `None` when it is too old to count.
    pub(crate) fn new(load: Option<(u32, u64)>, sessions: u32) -> Self {
        Self {
            load: load.map(|(figure, _)| figure),
            load_age_seconds: load.map(|(_, age)| age),
            sessions,
        }
    }
}

/// The answer of `POST /t3code`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct T3View {
    hosted: bool,
    #[serde(flatten)]
    t3: T3,
    #[serde(rename = "box")]
    share: Share,
}

impl T3View {
    pub(crate) async fn new(status_file: Option<&Path>, share: Share) -> Self {
        Self {
            hosted: true,
            t3: T3::read(status_file).await,
            share,
        }
    }
}
