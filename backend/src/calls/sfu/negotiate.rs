//! SDP both ways: the page's one offer, and the SFU's offers of the others'
//! tracks after it.

use super::super::wire::ServerMsg;
use super::client::Client;
use losos_calls_core::tap::Kind;
use losos_calls_core::tracks::{Lines, Track};
use std::sync::Weak;
use str0m::change::{SdpAnswer, SdpApi, SdpOffer};
use str0m::media::{Direction, MediaKind, Mid};

/// str0m's offer in the making.
struct Change<'a>(SdpApi<'a>);

impl Lines<Mid> for Change<'_> {
    fn add(&mut self, kind: Kind, stream: String) -> Mid {
        let kind = match kind {
            Kind::Audio => MediaKind::Audio,
            Kind::Video => MediaKind::Video,
        };
        self.0
            .add_media(kind, Direction::SendOnly, Some(stream), None, None)
    }

    fn stop(&mut self, line: Mid) {
        self.0.stop_media(line);
    }
}

impl Client {
    /// The page's offer. Only one is taken: the page sends its audio and
    /// video once and mutes by replacing tracks, so every later change is
    /// the SFU's to offer and there is no glare to resolve.
    pub(super) fn offer(&mut self, sdp: &str, others: Vec<Weak<Track<Mid>>>) {
        if self.ready() {
            return self.fail("renegotiation");
        }
        let Ok(offer) = SdpOffer::from_sdp_string(sdp) else {
            return self.fail("badSdp");
        };
        match self.rtc_mut().sdp_api().accept_offer(offer) {
            Ok(answer) => {
                let _ = self.out().send(ServerMsg::Answer {
                    sdp: answer.to_sdp_string(),
                });
                self.set_ready(true);
                for track in others {
                    self.heard_mut().open(track);
                }
            }
            Err(e) => {
                tracing::info!("p{}: offer refused: {e}", self.seat().pid());
                self.fail("badSdp");
            }
        }
    }

    pub(super) fn answer(&mut self, sdp: &str) {
        let Some(pending) = self.pending_mut().take() else {
            return;
        };
        let Ok(answer) = SdpAnswer::from_sdp_string(sdp) else {
            return self.fail("badSdp");
        };
        if let Err(e) = self.rtc_mut().sdp_api().accept_answer(pending, answer) {
            tracing::info!("p{}: answer refused: {e}", self.seat().pid());
            return self.fail("badSdp");
        }
        self.heard_mut().answered();
    }

    /// Offer the page the m-lines it is missing, if any and none is pending.
    pub(super) fn negotiate(&mut self) {
        if !self.ready() || self.pending().is_some() {
            return;
        }
        let (rtc, heard) = self.both_mut();
        let mut change = Change(rtc.sdp_api());
        heard.offer(&mut change);
        if !change.0.has_changes() {
            return;
        }
        if let Some((offer, pending)) = change.0.apply() {
            let _ = self.out().send(ServerMsg::Offer {
                sdp: offer.to_sdp_string(),
            });
            self.set_pending(Some(pending));
        }
    }
}
