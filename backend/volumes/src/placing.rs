//! The boxes in reach, over this box's hivemind.

use crate::relay::Hivemind;

/// This box and the ones it is paired with, as they answered just now.
pub type Places = losos_volumes_core::placing::Places<Hivemind>;
