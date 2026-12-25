//! The tracks one member receives, and the lines they are offered on.

use alloc::string::String;
use alloc::sync::Weak;
use alloc::vec::Vec;

use super::Track;
use crate::ids::ParticipantId;
use crate::tap::Kind;
use crate::wire::StreamId;

/// An SDP offer being written.
pub trait Lines<Line> {
    /// A new send-only line for a `kind` track of `stream`.
    fn add(&mut self, kind: Kind, stream: String) -> Line;
    fn stop(&mut self, line: Line);
}

/// A track's line to this member. `Opening` and `Closing` wait for the
/// page's answer to the offer they went out in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way<Line> {
    New,
    Opening(Line),
    Open(Line),
    Closing(Line),
}

impl<Line: Copy> Way<Line> {
    fn line(self) -> Option<Line> {
        match self {
            Way::New => None,
            Way::Opening(line) | Way::Open(line) | Way::Closing(line) => Some(line),
        }
    }
}

#[derive(Debug)]
struct Entry<Line> {
    track: Weak<Track<Line>>,
    way: Way<Line>,
}

/// Every track one member is sent.
#[derive(Debug)]
pub struct Heard<Line> {
    entries: Vec<Entry<Line>>,
    /// An agent's page hears the call and never sees it: no video is
    /// offered to it, which spares the box and the page the picture it
    /// would only throw away.
    audio_only: bool,
}

impl<Line: Copy + Eq> Heard<Line> {
    #[must_use]
    pub const fn new(audio_only: bool) -> Self {
        Heard {
            entries: Vec::new(),
            audio_only,
        }
    }

    /// Someone else in the call opened `track`.
    pub fn open(&mut self, track: Weak<Track<Line>>) {
        let video = |one: &Weak<Track<Line>>| {
            one.upgrade()
                .is_some_and(|track| track.kind() == Kind::Video)
        };
        if self.audio_only && video(&track) {
            return;
        }
        self.entries.push(Entry {
            track,
            way: Way::New,
        });
    }

    /// Write into `lines` what the page must be offered: a line for each new
    /// track, and an end to each line whose track is gone. Only to be called
    /// when the page has answered the offer before.
    pub fn offer(&mut self, lines: &mut impl Lines<Line>) {
        for entry in &mut self.entries {
            match (entry.way, entry.track.upgrade()) {
                (Way::New, Some(track)) => {
                    let stream = StreamId::of(*track.origin(), track.screen());
                    entry.way = Way::Opening(lines.add(track.kind(), stream));
                }
                (Way::Open(line), None) => {
                    lines.stop(line);
                    entry.way = Way::Closing(line);
                }
                _ => {}
            }
        }
    }

    /// The page answered the last offer.
    pub fn answered(&mut self) {
        for entry in &mut self.entries {
            if let Way::Opening(line) = entry.way {
                entry.way = Way::Open(line);
            }
        }
        self.entries
            .retain(|entry| !matches!(entry.way, Way::Closing(_)));
    }

    /// The line that carries `origin`'s track `theirs` to this member, once
    /// the page has agreed to it.
    #[must_use]
    pub fn line_for(&self, origin: ParticipantId, theirs: Line) -> Option<Line> {
        let entry = self.entries.iter().find(|entry| {
            let track = entry.track.upgrade();
            track.is_some_and(|track| *track.origin() == origin && *track.line() == theirs)
        })?;
        match entry.way {
            Way::Open(line) => Some(line),
            _ => None,
        }
    }

    /// Whose track this member gets on `line`, and the line that member
    /// sends it on: where a request for a keyframe goes.
    #[must_use]
    pub fn source_of(&self, line: Line) -> Option<(ParticipantId, Line)> {
        let entry = self
            .entries
            .iter()
            .find(|entry| entry.way.line() == Some(line))?;
        let track = entry.track.upgrade()?;
        Some((*track.origin(), *track.line()))
    }
}
