//! What to do with a change from the other end when both may have changed
//! the same path. Both ends ask the same question of the same two stamps, so
//! they agree without another word.

use core::cmp::Ordering;

use crate::Stamp;

/// Which end this is. The edge's copy counts when nothing else decides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// Where T3 Code runs.
    Edge,
    /// Where the agent runs.
    Worker,
}

/// What to do with a change that came in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// It is so already.
    Same,
    /// Make it so.
    Take,
    /// Keep one's own. The other end takes it over, as it is on its way.
    Keep,
    /// Keep one's own and send it.
    Send,
}

/// One path in the eyes of this end when a change to it comes in.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Meeting<'stamp> {
    here: Option<&'stamp Stamp>,
    known: Option<&'stamp Stamp>,
    base: Option<&'stamp Stamp>,
    new: Option<&'stamp Stamp>,
}

impl Side {
    /// `here` is what this end has, `known` what both last had, `base` what
    /// the sender took for that, and `new` what it wants. If nobody else
    /// changed the path the change is taken. Otherwise the newer file wins,
    /// a file wins over its deletion, and the edge wins the rest.
    #[must_use]
    pub fn settle(
        self,
        here: Option<&Stamp>,
        known: Option<&Stamp>,
        base: Option<&Stamp>,
        new: Option<&Stamp>,
    ) -> Verdict {
        let meeting = Meeting {
            here,
            known,
            base,
            new,
        };
        meeting.verdict(self)
    }
}

impl Meeting<'_> {
    fn verdict(self, side: Side) -> Verdict {
        let unsent = self.here != self.known;
        let agreed = !unsent && self.known == self.base;
        if self.here == self.new && !(agreed && self.is_file()) {
            Verdict::Same
        } else if agreed {
            // Also a file that looks as it did: only another content in the
            // same moment makes the other end send that.
            Verdict::Take
        } else {
            match (self.own_wins(side), unsent) {
                (false, _) => Verdict::Take,
                (true, false) => Verdict::Keep,
                (true, true) => Verdict::Send,
            }
        }
    }

    fn is_file(self) -> bool {
        self.new.is_some_and(|new| new.changed().is_some())
    }

    fn own_wins(self, side: Side) -> bool {
        let (Some(here), Some(new)) = (self.here, self.new) else {
            return self.here.is_some();
        };
        match here
            .changed()
            .zip(new.changed())
            .map(|(mine, theirs)| mine.cmp(&theirs))
        {
            Some(Ordering::Greater) => true,
            Some(Ordering::Less) => false,
            Some(Ordering::Equal) | None => side == Side::Edge,
        }
    }
}
