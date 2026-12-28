//! What str0m says happened on one member's connection, and what the other
//! members have of it.

use super::super::admit::ParticipantId;
use super::client::Client;
use losos_calls_core::tap::Kind;
use losos_calls_core::tracks::Track;
use std::sync::Weak;
use std::time::Instant;
use str0m::media::{Direction, KeyframeRequest, KeyframeRequestKind, MediaData, MediaKind, Mid};
use str0m::{Event, IceConnectionState, Input};

/// Something one member's connection has for the others in the call.
pub(super) enum Passed {
    TrackOpen(ParticipantId, Weak<Track<Mid>>),
    MediaData(ParticipantId, Box<MediaData>),
    /// From, the request, the member whose track it is, that track's mid.
    KeyframeRequest(ParticipantId, KeyframeRequest, ParticipantId, Mid),
}

impl Passed {
    pub(super) fn origin(&self) -> ParticipantId {
        match self {
            Passed::TrackOpen(pid, _)
            | Passed::MediaData(pid, _)
            | Passed::KeyframeRequest(pid, _, _, _) => *pid,
        }
    }
}

impl Client {
    pub(super) fn event(&mut self, event: Event) -> Option<Passed> {
        let pid = *self.seat().pid();
        match event {
            // A pair that went quiet comes back with the page's next
            // binding request, so the member stays for a while.
            Event::IceConnectionStateChange(IceConnectionState::Disconnected) => {
                self.lost_mut().quiet(Instant::now());
                None
            }
            Event::IceConnectionStateChange(
                IceConnectionState::Connected | IceConnectionState::Completed,
            ) => {
                self.lost_mut().back();
                None
            }
            Event::Connected => {
                tracing::info!("p{pid} connected");
                None
            }
            Event::MediaAdded(media) => {
                // Only what the page sends comes in; the SFU's own send-only
                // m-lines are added through negotiate().
                if !matches!(media.direction, Direction::RecvOnly | Direction::SendRecv) {
                    return None;
                }
                let kind = match media.kind {
                    MediaKind::Audio => Kind::Audio,
                    MediaKind::Video => Kind::Video,
                };
                let track = self.sent_mut().open(pid, media.mid, kind);
                Some(Passed::TrackOpen(pid, track))
            }
            Event::MediaData(data) => {
                if !data.contiguous {
                    self.keyframe_request(
                        KeyframeRequest {
                            mid: data.mid,
                            rid: data.rid,
                            kind: KeyframeRequestKind::Pli,
                        },
                        data.mid,
                    );
                }
                Some(Passed::MediaData(pid, Box::new(data)))
            }
            Event::KeyframeRequest(request) => {
                let (source, line) = self.heard().source_of(request.mid)?;
                Some(Passed::KeyframeRequest(pid, request, source, line))
            }
            _ => None,
        }
    }

    /// Send this member a frame `origin` sent.
    pub(super) fn media_out(&mut self, origin: ParticipantId, data: &MediaData) {
        let Some(mid) = self.heard().line_for(origin, data.mid) else {
            return;
        };
        let Some(writer) = self.rtc_mut().writer(mid) else {
            return;
        };
        let Some(pt) = writer.match_params(data.params) else {
            return;
        };
        if let Err(e) = writer.write(pt, data.network_time, data.time, data.data.clone()) {
            tracing::info!("p{}: write: {e}", self.seat().pid());
            self.rtc_mut().disconnect();
            return;
        }
        // str0m packs one waiting frame per line each time it is told the
        // time, and refuses a line's 513th. A gap in a member's media lets
        // more than that out at once, so this frame is packed now.
        self.input(Input::Timeout(Instant::now()));
    }

    pub(super) fn keyframe_request(&mut self, request: KeyframeRequest, mid: Mid) {
        if let Some(mut writer) = self.rtc_mut().writer(mid) {
            let _ = writer.request_keyframe(request.rid, request.kind);
        }
    }
}

#[cfg(test)]
mod tests;
