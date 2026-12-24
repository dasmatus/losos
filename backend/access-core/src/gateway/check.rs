//! What a box asks a gateway, and how it judges the answers, in two round
//! trips: [`Hello`] to [`Introduced::check`], then a [`Challenge`] and an
//! [`AttestAnswer`] to [`Introduced::judge`]. A [`Refusal`] says why a
//! gateway is not trusted, and whether that is proof of tampering.

mod anchors;
mod fees;
mod introduce;
mod judge;
mod measured;
mod refusal;
mod settings;
mod wire;

pub use anchors::{Anchors, Image};
pub use fees::{FeeShare, Fees};
pub use introduce::{Asked, Introduced};
pub use judge::{Challenge, Verdict};
pub use measured::Measured;
pub use refusal::Refusal;
pub use settings::{EdgeSettings, MarketSettings, PassportFields, Settings};
pub use wire::{AttestAnswer, AttestRequest, Hello, TpmIdentity};

#[cfg(test)]
mod tests;
