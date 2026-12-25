//! Every pass of the loop: datagrams to the connection they are for, what
//! comes out to the others in the call, and members who are gone let go.

use super::event::Passed;
use super::{Datagram, Sfu};
use std::collections::VecDeque;
use std::time::{Duration, Instant};
use str0m::net::{Protocol, Receive};
use str0m::Input;

impl Sfu {
    pub(super) fn datagram(&mut self, datagram: &Datagram) {
        let Ok(contents) = datagram.data().as_slice().try_into() else {
            return;
        };
        let input = Input::Receive(
            Instant::now(),
            Receive {
                proto: Protocol::Udp,
                source: datagram.source(),
                destination: datagram.destination(),
                contents,
            },
        );
        if let Some(client) = self
            .clients
            .iter_mut()
            .find(|one| one.rtc().accepts(&input))
        {
            client.input(input);
        }
    }

    /// Drop members whose connection died or whose page left.
    pub(super) fn reap(&mut self) {
        let now = Instant::now();
        let mut left = Vec::new();
        self.clients.retain(|client| {
            let alive = client.rtc().is_alive() && !client.out().is_closed();
            if !alive {
                left.push(*client.seat().pid());
            }
            alive
        });
        let mut calls = Vec::new();
        for pid in left {
            tracing::info!("p{pid} left");
            if let Some(call) = self.calls.leave(pid, now) {
                calls.push(call);
            }
        }
        for call in calls {
            // A guest stays only while someone of the room is there.
            let stranded = self.calls.stranded_guests(&call);
            for client in self
                .clients
                .iter_mut()
                .filter(|one| stranded.contains(one.seat().pid()))
            {
                client.fail("ended");
            }
            self.announce(&call);
        }
    }

    /// Poll every member until str0m has nothing more to say, pass on what
    /// came out, and return when the loop must next wake up.
    pub(super) fn drive(&mut self) -> Instant {
        let mut queue = VecDeque::new();
        loop {
            self.reap();
            let mut timeout = Instant::now() + Duration::from_millis(100);
            for client in &mut self.clients {
                timeout = timeout.min(client.poll(&self.sockets, &mut queue));
            }
            if queue.is_empty() {
                self.rings.follow(&self.calls, Instant::now());
                return timeout;
            }
            while let Some(passed) = queue.pop_front() {
                self.propagate(&passed);
            }
        }
    }

    /// Hand `passed` to everyone who hears the member it came from.
    fn propagate(&mut self, passed: &Passed) {
        let pid = passed.origin();
        let Some(at) = self.clients.iter().position(|one| *one.seat().pid() == pid) else {
            return;
        };
        let (before, rest) = self.clients.split_at_mut(at);
        let Some((origin, after)) = rest.split_first_mut() else {
            return;
        };
        if let (Passed::MediaData(_, data), Some(tap)) = (passed, self.tap.as_mut()) {
            let (mid, pts) = (data.mid.to_string(), data.time.numer());
            tap.record(pid, &mid, origin.sent().kind(data.mid), pts, &data.data);
        }
        for client in before
            .iter_mut()
            .chain(after)
            .filter(|one| one.seat().hears(origin.seat()))
        {
            match passed {
                Passed::TrackOpen(_, track) => client.heard_mut().open(track.clone()),
                Passed::MediaData(_, data) => client.media_out(pid, data),
                Passed::KeyframeRequest(_, request, source, mid) => {
                    if *client.seat().pid() == *source {
                        client.keyframe_request(*request, *mid);
                    }
                }
            }
        }
    }
}
