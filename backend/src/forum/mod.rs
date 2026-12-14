//! LosOS Forum and the blogs (the `losos-forum` binary, modules/forum.nix).
//!
//! A forum in the shape people know from Discourse and phpBB, boards of
//! categories with threaded topics, plus live channels in the shape of a
//! Discord or Slack server, and beside it a blog for each person on the
//! box that the fediverse can follow over ActivityPub. A blog post's
//! comments are a Forum topic in the Blog comments category, whether they
//! are written on the box or answered from Mastodon.
//!
//! Every page is drawn on the box ([`losos_page::forum`]) in the admin UI's
//! markup, so it reads the same with and without JavaScript and a search
//! engine finds each topic at its own address. Reading is open to anyone
//! nginx lets through; writing needs a LosOS Login person, and the box's
//! connection must pass the gate the marketplace and the Forum share
//! (`losos-gate`): an official edge or the main cluster, never a local
//! gateway alone and never no edge at all.
//!
//! Data: one SQLite file ([`store`]). The service listens on a Unix socket
//! only nginx's group may open, which is what makes the person nginx names
//! in `X-Losos-Forum-User` believable.
#![forbid(unsafe_code)]

pub mod activitypub;
pub mod server;
pub mod store;

/// The gate's answer, as the pages and the API use it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gate {
    pub open: bool,
    /// `noEdge`, `secondaryPath` or `unknownTier` while closed.
    pub reason: Option<String>,
}

impl Gate {
    #[must_use]
    pub fn open() -> Gate {
        Gate {
            open: true,
            reason: None,
        }
    }
    #[must_use]
    pub fn closed(reason: &str) -> Gate {
        Gate {
            open: false,
            reason: Some(reason.to_string()),
        }
    }
}
