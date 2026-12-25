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

pub(super) struct Client {
    pub(super) seat: Seat,
    pub(super) out: mpsc::UnboundedSender<ServerMsg>,
    pub(super) rtc: Rtc,
    /// The page's first offer is answered; the SFU may offer from now on.
    pub(super) ready: bool,
    pub(super) pending: Option<SdpPendingOffer>,
    pub(super) sent: Sent<Mid>,
    pub(super) heard: Heard<Mid>,
    /// The page says it is sharing its screen.
    pub(super) screen: bool,
    pub(super) lost: Lost<Instant>,
}

impl Client {
    pub(super) fn input(&mut self, input: Input) {
        if !self.rtc.is_alive() {
            return;
        }
        if let Err(e) = self.rtc.handle_input(input) {
            tracing::info!("p{}: {e}", self.seat.pid);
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
                    tracing::info!("p{}: {e}", self.seat.pid);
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
                    tracing::info!("p{} lost for {grace}s", self.seat.pid);
                    self.rtc.disconnect();
                    return Instant::now();
                }
                Output::Transmit(packet) => {
                    if let Some(socket) = sockets.iter().find(|one| one.offered == packet.source) {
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
