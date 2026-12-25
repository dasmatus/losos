//! The market's bounds as this box holds them. The registrar's own are
//! authoritative; these stop obvious nonsense leaving the box.

/// A bound on a number of units, replicas or USDC base units.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Amount {
    /// The most units one order may ask for.
    Quantity,
    UnitPrice,
    Capacity,
    /// Most replicas in one machine order.
    Replicas,
    /// No model has a context this long; the edge holds a request to its own.
    AnswerTokens,
    /// The edge's bounds on a meter's hourly limit (`MIN_SPEND_PER_HOUR` and
    /// `MAX_SPEND_PER_HOUR` in edge/registrar/src/meter.rs): a cent to a
    /// hundred dollars, in USDC base units.
    LeastSpendPerHour,
    MostSpendPerHour,
}

impl Amount {
    #[must_use]
    pub fn value(self) -> u64 {
        match self {
            Self::Quantity | Self::UnitPrice => 1_000_000,
            Self::Capacity => 1_000_000_000,
            Self::Replicas => 10,
            Self::AnswerTokens => 1 << 20,
            Self::LeastSpendPerHour => 10_000,
            Self::MostSpendPerHour => 100_000_000,
        }
    }
}

/// A bound on a length: bytes of a text, or entries of a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Size {
    /// A listing or order id: `lst_` or `ord_` and lowercase hex.
    Id,
    DomainName,
    /// Cloud-init user data; the edge's own limit.
    UserData,
    ChatMessages,
    PromptBytes,
    StopStrings,
    StopString,
}

impl Size {
    #[must_use]
    pub fn value(self) -> usize {
        match self {
            Self::Id | Self::StopString => 64,
            Self::DomainName => 253,
            Self::UserData => 16 * 1024,
            Self::ChatMessages => 256,
            Self::PromptBytes => 256 * 1024,
            Self::StopStrings => 4,
        }
    }
}
