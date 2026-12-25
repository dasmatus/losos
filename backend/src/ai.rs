//! The AI master switch and each feature's own toggle, as lososd and
//! losos-repos read them from the environment `modules/ai.nix` writes. The
//! rule is [`Switches`], in `backend/ai-core`.

use losos_ai_core::ai::Switches;
use serde_json::Value;

fn switches() -> Switches<impl Fn(&str) -> Option<String>> {
    Switches::of(|name| std::env::var(name).ok())
}

/// The master switch is on: no AI feature may run.
#[must_use]
pub fn disable() -> bool {
    switches().disable()
}

/// Whether this feature is refused: the master switch, or its own toggle
/// set to off.
#[must_use]
pub fn blocked(feature: &str) -> bool {
    switches().blocked(feature)
}

/// Whether this feature may run.
#[must_use]
pub fn allowed(feature: &str) -> bool {
    switches().allowed(feature)
}

/// `GET /api/ai`: the master switch and each feature as they are now.
#[must_use]
pub fn view() -> Value {
    switches().view()
}
