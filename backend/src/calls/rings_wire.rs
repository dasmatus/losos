//! What a page hears on `GET /calls/api/rings`, one JSON object per frame:
//! `rings {rings}` once on opening, `ring {ring}` when a call starts to
//! ring, `over {call, missed}` when it was answered, declined or missed.

pub use losos_calls_core::rings_wire::{DeclineCall, RingInfo, RingMsg};
