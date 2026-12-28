//! The loop doing what the signalling side asked.

use super::super::admit::{CallId, ParticipantId, Refusal, UserId};
use super::super::rings::Page;
use super::super::wire::ServerMsg;
use super::{Command, Sfu};
use std::time::Instant;

impl Sfu {
    pub(super) fn command(&mut self, command: Command) {
        let now = Instant::now();
        match command {
            Command::Create {
                id,
                creator,
                room,
                invited,
                video,
                reply,
            } => {
                let made = self.calls.create(id, creator, &room, invited, video, now);
                let _ = reply.send(made);
            }
            Command::Join {
                call,
                who,
                out,
                reply,
            } => {
                let _ = reply.send(self.join(&call, who, out, now));
            }
            Command::Offer { pid, sdp } => self.offer(pid, &sdp),
            Command::Answer { pid, sdp } => {
                if let Some(client) = self.client(pid) {
                    client.answer(&sdp);
                }
            }
            Command::Leave { pid, reply } => {
                let last = self.leave(pid);
                if let Some(reply) = reply {
                    let _ = reply.send(last);
                }
            }
            Command::Screen { pid, on } => self.screen(pid, on),
            Command::Relay { from, to, body } => self.relay(from, to, body),
            Command::Invite {
                call,
                pid,
                user,
                invite,
                reply,
            } => {
                let _ = reply.send(self.calls.invite(&call, pid, &user, invite, now));
            }
            Command::Broadcast {
                call,
                pid,
                user,
                on,
                reply,
            } => {
                let _ = reply.send(self.broadcast(&call, pid, &user, on));
            }
            Command::Ring { call, sign } => self.ring(&call, sign),
            Command::Watch { user, out } => self.rings.watch(user, Page::new(out), now),
            Command::Decline { call, user } => self.decline(&call, &user),
        }
    }

    /// The page's offer, and the tracks of everyone else in its call.
    fn offer(&mut self, pid: ParticipantId, sdp: &str) {
        let Some(at) = self.clients.iter().position(|one| *one.seat().pid() == pid) else {
            return;
        };
        let seat = self.clients[at].seat();
        let others = self
            .clients
            .iter()
            .filter(|other| seat.hears(other.seat()))
            .flat_map(|other| other.sent().shared())
            .collect();
        self.clients[at].offer(sdp, others);
    }

    /// `pid` left. Returns whether nobody of the room is left in its call.
    fn leave(&mut self, pid: ParticipantId) -> bool {
        let call = self.client(pid).map(|client| {
            client.rtc_mut().disconnect();
            client.seat().call().clone()
        });
        self.reap();
        call.is_none_or(|id| !self.calls.has_people(&id))
    }

    fn screen(&mut self, pid: ParticipantId, on: bool) {
        let Some(client) = self.client(pid).filter(|client| client.screen() != on) else {
            return;
        };
        client.set_screen(on);
        let call = client.seat().call().clone();
        self.announce(&call);
    }

    fn relay(&self, from: ParticipantId, to: ParticipantId, body: serde_json::Value) {
        let seated = |pid| self.clients.iter().find(|one| *one.seat().pid() == pid);
        let (Some(sender), Some(taker)) = (seated(from), seated(to)) else {
            return;
        };
        if *sender.seat().call() == *taker.seat().call() {
            let _ = taker.out().send(ServerMsg::Relay { from, body });
        }
    }

    fn broadcast(
        &mut self,
        call: &CallId,
        pid: ParticipantId,
        user: &UserId,
        on: bool,
    ) -> Result<(), Refusal> {
        self.calls.stream(call, pid, user, on)?;
        tracing::info!(
            "p{pid} {} streaming call {}",
            if on { "is" } else { "stopped" },
            call.value()
        );
        self.announce(call);
        Ok(())
    }
}
