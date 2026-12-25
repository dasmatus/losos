//! Calls ringing on every page of the box. Only a page at `/chat/` runs the
//! Matrix client that hears a call's notification, so the SFU, which knows
//! who a call invites and who is in it, tells the person's other pages. It
//! rings once its caller is in it, until a person joins or declines.

use alloc::string::ToString;
use alloc::vec::Vec;
use core::time::Duration;

use crate::calls::{Call, Calls};
use crate::ids::{CallId, UserId};
use crate::moment::Moment;
use crate::rings_wire::{RingInfo, RingMsg};
use crate::sign::Sign;

mod bell;

use bell::{Bell, Ring};

/// A page that listens for rings.
pub trait Page {
    /// Say `msg` to the page; one that is gone hears nothing.
    fn say(&self, msg: RingMsg);

    /// Whether the page is gone.
    fn is_closed(&self) -> bool;
}

struct Listener<Out> {
    user: UserId,
    out: Out,
}

/// The rings going on and the pages that hear them.
pub struct Rings<Now, Out> {
    rings: Vec<Ring<Now>>,
    pages: Vec<Listener<Out>>,
}

impl<Now, Out> Default for Rings<Now, Out> {
    fn default() -> Self {
        Rings {
            rings: Vec::new(),
            pages: Vec::new(),
        }
    }
}

impl<Now: Moment, Out: Page> Rings<Now, Out> {
    /// As long as MSC4075 recommends, and as LosOS Chat's own ring.
    fn lasts() -> Duration {
        Duration::from_secs(90)
    }

    /// Open pages one person can listen on; the oldest makes room.
    fn most_pages() -> usize {
        32
    }

    /// Ring `call` once its caller is in it.
    pub fn add(&mut self, call: &CallId, sign: Sign) {
        if self.rings.iter().all(|ring| ring.call() != call) {
            self.rings.push(
                Ring::build()
                    .call(call.clone())
                    .sign(sign)
                    .ringing(None)
                    .done(),
            );
        }
    }

    /// Tell a page of `user`'s what rings them now, and from here on.
    pub fn watch(&mut self, user: UserId, out: Out, now: Now) {
        let rings = self
            .rings
            .iter()
            .filter_map(|ring| ring.ringing().as_ref())
            .filter(|bell| bell.people().contains(&user))
            .map(|bell| bell.info(now))
            .collect();
        out.say(RingMsg::Rings { rings });
        if self.pages.iter().filter(|page| page.user == user).count() >= Self::most_pages() {
            if let Some(oldest) = self.pages.iter().position(|page| page.user == user) {
                self.pages.remove(oldest);
            }
        }
        self.pages.push(Listener { user, out });
    }

    /// `user` says no to `call`; whether it was ringing them.
    pub fn decline(&mut self, call: &CallId, user: &UserId) -> bool {
        let rang = self
            .rings
            .iter_mut()
            .find(|ring| ring.call() == call)
            .and_then(|ring| ring.ringing_mut().as_mut())
            .is_some_and(|bell| bell.people_mut().remove(user));
        if rang {
            self.tell_over(call, user, false);
        }
        rang
    }

    /// Bring the rings in step with who is in the calls: start, stop for
    /// the people who joined, and end with the call or the time.
    pub fn follow(&mut self, calls: &Calls<Now>, now: Now) {
        self.pages.retain(|page| !page.out.is_closed());
        for mut ring in core::mem::take(&mut self.rings) {
            if let Some(call) = calls.get(ring.call()) {
                if self.step(&mut ring, call, now) {
                    self.rings.push(ring);
                }
            } else {
                self.end(&ring);
            }
        }
    }

    /// One ring's step; whether it goes on.
    fn step(&mut self, ring: &mut Ring<Now>, call: &Call<Now>, now: Now) -> bool {
        let inside = |user: &UserId| {
            let mut people = call.members().values().filter(|member| member.is_person());
            people.any(|member| member.user() == user)
        };
        let subject = ring.call().clone();
        let Some(bell) = ring.ringing_mut().as_mut() else {
            if inside(call.creator()) {
                self.start(ring, call, now);
            }
            return true;
        };
        let answered: Vec<UserId> = bell
            .people()
            .iter()
            .filter(|user| inside(user))
            .cloned()
            .collect();
        for user in &answered {
            bell.people_mut().remove(user);
            self.tell_over(&subject, user, false);
        }
        let (over, nobody) = (now >= *bell.until(), bell.people().is_empty());
        if over || !call.has_people() {
            self.end(ring);
            return false;
        }
        !nobody
    }

    fn start(&mut self, ring: &mut Ring<Now>, call: &Call<Now>, now: Now) {
        let mut people = call.invited().clone();
        people.retain(|user| call.members().values().all(|member| member.user() != user));
        people.remove(call.creator());
        let bell = Bell::build()
            .people(people)
            .until(now + Self::lasts())
            .info(
                RingInfo::build()
                    .call(ring.call().value().clone())
                    .room(call.room().clone())
                    .room_name(ring.sign().room_name().clone())
                    .caller(call.creator().to_string())
                    .caller_name(ring.sign().caller_name().clone())
                    .video(call.video())
                    .left(0)
                    .done(),
            )
            .done();
        for page in self
            .pages
            .iter()
            .filter(|page| bell.people().contains(&page.user))
        {
            let ring = bell.info(now);
            page.out.say(RingMsg::Ring { ring });
        }
        ring.set_ringing(Some(bell));
    }

    /// The ring is over, unanswered, for everyone it still rang.
    fn end(&self, ring: &Ring<Now>) {
        for user in ring.ringing().iter().flat_map(Bell::people) {
            self.tell_over(ring.call(), user, true);
        }
    }

    fn tell_over(&self, call: &CallId, user: &UserId, missed: bool) {
        for page in self.pages.iter().filter(|page| &page.user == user) {
            page.out.say(RingMsg::Over {
                call: call.value().clone(),
                missed,
            });
        }
    }
}

#[cfg(test)]
mod tests;
