//! A page joining a call: admitted by the call's rules, then given its own
//! ICE-lite peer connection on the SFU's addresses.

use super::super::admit::{CallId, ParticipantId, Refusal};
use super::super::wire::ServerMsg;
use super::{Client, Sfu, Who};
use losos_calls_core::lost::Lost;
use losos_calls_core::seat::Seat;
use losos_calls_core::tracks::{Heard, Sent};
use std::time::Instant;
use str0m::{Candidate, Rtc};
use tokio::sync::mpsc;

impl Sfu {
    /// Admit `who` to `call` and tell everyone in it; the new pid, or why not.
    pub(super) fn join(
        &mut self,
        call: &CallId,
        who: Who,
        out: mpsc::UnboundedSender<ServerMsg>,
        now: Instant,
    ) -> Result<ParticipantId, Refusal> {
        let pid = self.next_pid;
        let mut agent_join = false;
        let admitted = match who {
            Who::Member {
                user,
                device,
                agent,
            } => {
                agent_join = agent;
                self.calls.admit(call, pid, user, &device, now)
            }
            Who::Guest { invite, name } => self.calls.admit_guest(call, pid, &invite, &name, now),
        };
        let video = admitted?.video;
        self.next_pid += 1;
        let mut rtc = Rtc::builder()
            .set_ice_lite(true)
            .clear_codecs()
            .enable_opus(true, false)
            .enable_vp8(true)
            .build(now);
        for addr in &self.addrs {
            match Candidate::host(*addr, "udp") {
                Ok(cand) => {
                    rtc.add_local_candidate(cand);
                }
                Err(err) => tracing::warn!("no candidate for {addr}: {err}"),
            }
        }
        let client = Client {
            seat: Seat {
                pid,
                call: call.clone(),
            },
            out,
            rtc,
            ready: false,
            pending: None,
            sent: Sent::default(),
            heard: Heard::new(agent_join),
            screen: false,
            lost: Lost::default(),
        };
        if agent_join {
            self.calls.mark_agent(call, pid);
        }
        let members = self.members(call);
        let _ = client.out.send(ServerMsg::Joined {
            you: pid,
            video,
            members,
        });
        self.clients.push(client);
        self.announce(call);
        Ok(pid)
    }
}
