//! Calls ringing on every page of the box. Only a page at `/chat/` runs the
//! Matrix client that hears a call's notification, so the SFU, which knows
//! who a call invites and who is in it, tells the person's other pages. It
//! rings once its caller is in it, until a person joins or declines.

use super::admit::{Call, CallId, Calls, Member, UserId};
use super::rings_wire::{RingInfo, RingMsg};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

/// How a call introduces itself, as the homeserver names things to its
/// caller ([`super::rooms::Rooms::sign`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sign {
    pub caller_name: String,
    /// The room's name, in a room of more than two.
    pub room_name: Option<String>,
}

struct Ring {
    call: CallId,
    sign: Sign,
    /// Whom it still rings; unset until the caller is in the call.
    ringing: Option<Bell>,
}

struct Bell {
    people: BTreeSet<UserId>,
    until: Instant,
    /// What the pages were told, but for the time left.
    info: RingInfo,
}

impl Bell {
    fn info(&self, now: Instant) -> RingInfo {
        let left = self.until.saturating_duration_since(now).as_millis();
        RingInfo {
            left: u64::try_from(left).unwrap_or(u64::MAX),
            ..self.info.clone()
        }
    }
}

struct Page {
    user: UserId,
    out: mpsc::UnboundedSender<RingMsg>,
}

/// The rings going on and the pages that hear them.
#[derive(Default)]
pub struct Rings {
    rings: Vec<Ring>,
    pages: Vec<Page>,
}

impl Rings {
    /// As long as MSC4075 recommends, and as LosOS Chat's own ring.
    fn lasts() -> Duration {
        Duration::from_secs(90)
    }

    /// Open pages one person can listen on; the oldest makes room.
    fn most_pages() -> usize {
        32
    }

    /// Ring `call` once its caller is in it.
    pub(crate) fn add(&mut self, call: &CallId, sign: Sign) {
        if self.rings.iter().all(|ring| &ring.call != call) {
            self.rings.push(Ring {
                call: call.clone(),
                sign,
                ringing: None,
            });
        }
    }

    /// Tell a page of `user`'s what rings them now, and from here on.
    pub(crate) fn watch(
        &mut self,
        user: UserId,
        out: mpsc::UnboundedSender<RingMsg>,
        now: Instant,
    ) {
        let rings = self
            .rings
            .iter()
            .filter_map(|ring| ring.ringing.as_ref())
            .filter(|bell| bell.people.contains(&user))
            .map(|bell| bell.info(now))
            .collect();
        let _ = out.send(RingMsg::Rings { rings });
        if self.pages.iter().filter(|page| page.user == user).count() >= Self::most_pages() {
            if let Some(oldest) = self.pages.iter().position(|page| page.user == user) {
                self.pages.remove(oldest);
            }
        }
        self.pages.push(Page { user, out });
    }

    /// `user` says no to `call`; whether it was ringing them.
    pub(crate) fn decline(&mut self, call: &CallId, user: &UserId) -> bool {
        let rang = self
            .rings
            .iter_mut()
            .find(|ring| &ring.call == call)
            .and_then(|ring| ring.ringing.as_mut())
            .is_some_and(|bell| bell.people.remove(user));
        if rang {
            self.tell_over(call, user, false);
        }
        rang
    }

    /// Bring the rings in step with who is in the calls: start, stop for
    /// the people who joined, and end with the call or the time.
    pub(crate) fn follow(&mut self, calls: &Calls, now: Instant) {
        self.pages.retain(|page| !page.out.is_closed());
        for mut ring in std::mem::take(&mut self.rings) {
            if let Some(call) = calls.get(&ring.call) {
                if self.step(&mut ring, call, now) {
                    self.rings.push(ring);
                }
            } else {
                self.end(&ring);
            }
        }
    }

    /// One ring's step; whether it goes on.
    fn step(&mut self, ring: &mut Ring, call: &Call, now: Instant) -> bool {
        let inside = |user: &UserId| {
            let mut people = call.members.values().filter(|member| member.is_person());
            people.any(|member| &member.user == user)
        };
        let Some(bell) = ring.ringing.as_mut() else {
            if inside(&call.creator) {
                self.start(ring, call, now);
            }
            return true;
        };
        let answered: Vec<UserId> = bell.people.iter().filter(|u| inside(u)).cloned().collect();
        for user in &answered {
            bell.people.remove(user);
            self.tell_over(&ring.call, user, false);
        }
        let (over, nobody) = (now >= bell.until, bell.people.is_empty());
        if over || !call.members.values().any(Member::is_person) {
            self.end(ring);
            return false;
        }
        !nobody
    }

    fn start(&mut self, ring: &mut Ring, call: &Call, now: Instant) {
        let mut people = call.invited.clone();
        people.retain(|user| call.members.values().all(|member| &member.user != user));
        people.remove(&call.creator);
        let bell = Bell {
            people,
            until: now + Self::lasts(),
            info: RingInfo {
                call: ring.call.0.clone(),
                room: call.room.clone(),
                room_name: ring.sign.room_name.clone(),
                caller: call.creator.to_string(),
                caller_name: ring.sign.caller_name.clone(),
                video: call.video,
                left: 0,
            },
        };
        for page in self.pages.iter().filter(|p| bell.people.contains(&p.user)) {
            let ring = bell.info(now);
            let _ = page.out.send(RingMsg::Ring { ring });
        }
        ring.ringing = Some(bell);
    }

    /// The ring is over, unanswered, for everyone it still rang.
    fn end(&self, ring: &Ring) {
        for user in ring.ringing.iter().flat_map(|bell| &bell.people) {
            self.tell_over(&ring.call, user, true);
        }
    }

    fn tell_over(&self, call: &CallId, user: &UserId, missed: bool) {
        for page in self.pages.iter().filter(|page| &page.user == user) {
            let _ = page.out.send(RingMsg::Over {
                call: call.0.clone(),
                missed,
            });
        }
    }
}

#[cfg(test)]
mod tests;
