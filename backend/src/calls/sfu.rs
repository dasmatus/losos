//! The forwarding loop: one str0m `Rtc` per member, every frame a member
//! sends handed to the other members of the same call.
//!
//! The loop is sans-IO str0m driven from one task: UDP datagrams from the
//! sockets, commands from the signalling sockets, and str0m's own timers
//! all arrive here, so call state needs no lock. The frames it forwards are
//! the browsers' ciphertext (see `admin-ui/app/src/calls/e2ee.ts`); the SFU
//! has no key and does not try to read them.
//!
//! Which track goes to whom is `losos_calls_core::tracks`, after str0m's own
//! SFU example: a member's incoming track is a strong `Arc` the member owns,
//! every other member holds a `Weak` to it and negotiates a send-only m-line
//! for it, and stops that m-line once the `Weak` is dead.

use super::admit::{CallId, Calls, ParticipantId};
use super::rings::Rings;
use super::tap::Tap;
use super::wire::{MemberInfo, ServerMsg};
use std::net::SocketAddr;

mod client;
mod command;
mod event;
mod forward;
mod join;
mod listen;
mod negotiate;
mod obey;
mod ring;
mod run;
mod socket;

use client::Client;
use socket::{Datagram, Socket};

pub use command::{Command, Reply, Who};
pub use listen::{Config, Media};

struct Sfu {
    calls: Calls,
    clients: Vec<Client>,
    sockets: Vec<Socket>,
    addrs: Vec<SocketAddr>,
    tap: Option<Tap>,
    next_pid: ParticipantId,
    rings: Rings,
}

impl Sfu {
    fn client(&mut self, pid: ParticipantId) -> Option<&mut Client> {
        self.clients.iter_mut().find(|one| *one.seat().pid() == pid)
    }

    fn members(&self, call: &CallId) -> Vec<MemberInfo> {
        let shares = |pid| {
            self.clients
                .iter()
                .any(|one| *one.seat().pid() == pid && one.screen())
        };
        self.calls.get(call).map_or_default(|held| {
            held.members()
                .iter()
                .map(|(pid, member)| MemberInfo::of(*pid, member, shares(*pid)))
                .collect()
        })
    }

    /// Tell everyone in `call` who is in it now.
    fn announce(&self, call: &CallId) {
        let members = self.members(call);
        let live = self.calls.get(call).and_then(|held| *held.live());
        for client in self.clients.iter().filter(|one| one.seat().call() == call) {
            let _ = client.out().send(ServerMsg::Members {
                members: members.clone(),
                live,
            });
        }
    }
}
