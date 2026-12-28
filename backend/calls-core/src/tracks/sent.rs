//! The tracks one member sends.

use alloc::sync::{Arc, Weak};
use alloc::vec::Vec;

use crate::ids::ParticipantId;
use crate::tap::Kind;

/// One track a member sends.
#[derive(Debug, losos_fields::Fields)]
#[fields(get(origin, line, screen), copy(kind))]
pub struct Track<Line> {
    origin: ParticipantId,
    /// The line it comes in on.
    line: Line,
    kind: Kind,
    /// The member's screen, which reaches the others as `p<pid>-screen`.
    screen: bool,
}

/// Every track of one member, alive as long as they are in the call.
#[derive(Debug, losos_fields::Fields)]
#[fields(names(value), get)]
pub struct Sent<Line>(Vec<Arc<Track<Line>>>);

impl<Line> Default for Sent<Line> {
    fn default() -> Self {
        Sent(Vec::new())
    }
}

impl<Line: Copy + Eq> Sent<Line> {
    /// `origin` sends `kind` on `line` from now on. A page offers its audio,
    /// its camera and then its screen: the second video line is the screen.
    pub fn open(&mut self, origin: ParticipantId, line: Line, kind: Kind) -> Weak<Track<Line>> {
        let screen = kind == Kind::Video && self.0.iter().any(|track| track.kind == Kind::Video);
        let track = Arc::new(Track {
            origin,
            line,
            kind,
            screen,
        });
        let shared = Arc::downgrade(&track);
        self.0.push(track);
        shared
    }

    /// The tracks as the others hold them.
    pub fn shared(&self) -> impl Iterator<Item = Weak<Track<Line>>> + '_ {
        self.0.iter().map(Arc::downgrade)
    }

    /// What comes in on `line`; audio for a line nobody opened.
    #[must_use]
    pub fn kind(&self, line: Line) -> Kind {
        self.0
            .iter()
            .find(|track| track.line == line)
            .map_or(Kind::Audio, |track| track.kind)
    }
}
