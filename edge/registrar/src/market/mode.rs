//! Whether the market moves test money or real money.
//!
//! The edge's USDC networks decide it: they are all test networks or all
//! live ones (`crate::stablecoin::UsdcOpts::test`). Each mode keeps its own
//! ledger (`ledger_path`), so a payment on a test chain can never become an
//! entitlement in the live ledger.

use serde::{Deserialize, Serialize};

/// The market's mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Test,
    Live,
}

impl Mode {
    /// The mode of a market settled on `usdc`'s networks.
    #[must_use]
    pub fn of(usdc: &crate::stablecoin::UsdcOpts) -> Self {
        if usdc.test() {
            Self::Test
        } else {
            Self::Live
        }
    }

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Test => "test",
            Self::Live => "live",
        }
    }
}

impl std::fmt::Display for Mode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mode_is_written_lowercase() {
        assert_eq!(serde_json::to_string(&Mode::Test).unwrap(), "\"test\"");
        assert_eq!(Mode::Live.to_string(), "live");
    }
}
