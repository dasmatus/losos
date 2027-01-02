//! Joining a local edge gateway, from Connect until the gateway has taken the
//! box. The gateway manages the box from that moment and not before: until
//! then the box keeps its own settings, and the Mesh page says what it waits
//! for.

use alloc::string::String;
use serde::Deserialize;

/// What an edge last said to this box: the file `losos-registrar announce`
/// keeps (`--answer-file`, `edge/registrar/src/announce/answer.rs`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct EdgeAnswer {
    url: String,
    taken: bool,
    manages: bool,
    status: Option<u16>,
}

/// Where a box that was connected to a gateway stands with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Joining {
    /// The gateway took the box, and manages it.
    Done,
    /// Nothing heard from it yet.
    Waiting,
    /// It did not answer the last call.
    Silent,
    /// Another box holds this box's name there.
    NameTaken,
    /// It does not take this box in.
    Refused,
    /// It took the box but manages none.
    ManagesNone,
}

impl Joining {
    /// The word `GET /api/edge` answers with.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Done => "done",
            Self::Waiting => "waiting",
            Self::Silent => "silent",
            Self::NameTaken => "nameTaken",
            Self::Refused => "refused",
            Self::ManagesNone => "managesNone",
        }
    }
}

impl EdgeAnswer {
    /// The file's text; anything else is no answer.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        serde_json::from_str(text).ok()
    }

    /// How the gateway at `url` stands to this box, by its last `answer`. One
    /// another edge gave says nothing about this one.
    #[must_use]
    pub fn joining(answer: Option<&Self>, url: &str) -> Joining {
        let bare = url.trim_end_matches('/');
        let Some(answer) = answer.filter(|said| said.url.trim_end_matches('/') == bare) else {
            return Joining::Waiting;
        };
        match (answer.taken, answer.manages, answer.status) {
            (true, true, _) => Joining::Done,
            (true, false, _) => Joining::ManagesNone,
            (false, _, Some(409)) => Joining::NameTaken,
            (false, _, Some(400..=499)) => Joining::Refused,
            (false, _, _) => Joining::Silent,
        }
    }
}
