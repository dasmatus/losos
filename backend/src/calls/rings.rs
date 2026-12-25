//! Calls ringing on every page of the box. Only a page at `/chat/` runs the
//! Matrix client that hears a call's notification, so the SFU, which knows
//! who a call invites and who is in it, tells the person's other pages. It
//! rings once its caller is in it, until a person joins or declines.

use super::rings_wire::RingMsg;
use losos_calls_core::rings;
pub use losos_calls_core::sign::Sign;
use std::time::Instant;
use tokio::sync::mpsc;

/// The rings going on and the pages that hear them.
pub type Rings = rings::Rings<Instant, Page>;

/// A page's websocket, as the SFU's loop reaches it.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub struct Page(mpsc::UnboundedSender<RingMsg>);

impl rings::Page for Page {
    fn say(&self, msg: RingMsg) {
        let _ = self.0.send(msg);
    }

    fn is_closed(&self) -> bool {
        self.0.is_closed()
    }
}

#[cfg(test)]
mod tests;
