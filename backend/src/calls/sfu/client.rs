//! One member's connection: what str0m is told, and what it wants done.

use super::super::wire::ServerMsg;
use super::event::Passed;
use super::socket::Socket;
use losos_calls_core::lost::Lost;
use losos_calls_core::seat::Seat;
use losos_calls_core::tracks::{Heard, Sent};
use std::collections::VecDeque;
use std::time::Instant;
use str0m::change::SdpPendingOffer;
use str0m::media::Mid;
use str0m::{Input, Output, Rtc};
use tokio::sync::mpsc;

#[derive(losos_fields::Fields)]
#[fields(
    get,
    set(ready, pending, screen),
    edit(rtc, pending, sent, heard, lost),
    build
)]
pub(super) struct Client {
    seat: Seat,
    out: mpsc::UnboundedSender<ServerMsg>,
    rtc: Rtc,
    /// The page's first offer is answered; the SFU may offer from now on.
    ready: bool,
    pending: Option<SdpPendingOffer>,
    sent: Sent<Mid>,
    heard: Heard<Mid>,
    /// The page says it is sharing its screen.
    screen: bool,
    lost: Lost<Instant>,
}

impl Client {
    /// The connection and what the page is sent, to change together.
    pub(super) fn both_mut(&mut self) -> (&mut Rtc, &mut Heard<Mid>) {
        (&mut self.rtc, &mut self.heard)
    }

    pub(super) fn input(&mut self, input: Input) {
        if !self.rtc.is_alive() {
            return;
        }
        if let Err(e) = self.rtc.handle_input(input) {
            tracing::info!("p{}: {e}", self.seat.pid());
            self.rtc.disconnect();
        }
    }

    pub(super) fn fail(&mut self, code: &str) {
        let _ = self.out.send(ServerMsg::Error { code: code.into() });
        self.rtc.disconnect();
    }

    /// Do what str0m asks until it waits, and return when to look again.
    /// What the others must have goes into `queue`.
    pub(super) fn poll(&mut self, sockets: &[Socket], queue: &mut VecDeque<Passed>) -> Instant {
        self.negotiate();
        loop {
            if !self.rtc.is_alive() {
                return Instant::now();
            }
            let output = match self.rtc.poll_output() {
                Ok(output) => output,
                Err(e) => {
                    tracing::info!("p{}: {e}", self.seat.pid());
                    self.rtc.disconnect();
                    return Instant::now();
                }
            };
            match output {
                Output::Timeout(due) => {
                    if let Some(look) = self.lost.next_look(due, Instant::now) {
                        return look;
                    }
                    let grace = Lost::<Instant>::grace().as_secs();
                    tracing::info!("p{} lost for {grace}s", self.seat.pid());
                    self.rtc.disconnect();
                    return Instant::now();
                }
                Output::Transmit(packet) => {
                    if let Some(socket) = sockets.iter().find(|one| one.offered() == packet.source)
                    {
                        socket.send(&packet.contents, packet.destination);
                    }
                }
                Output::Event(event) => {
                    if let Some(passed) = self.event(event) {
                        queue.push_back(passed);
                    }
                }
            }
        }
    }
}
