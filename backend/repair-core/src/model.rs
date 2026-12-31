//! OpenCode's hosted models that need no account, in the order they are
//! asked: first the ones that keep nothing and train on nothing.

/// One model, by what <https://opencode.ai/docs/zen> says of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Model {
    DeepSeekFlash,
    HyFlash,
    BigPickle,
    MimoFlash,
    Flint,
    NemotronSuper,
}

impl Model {
    #[must_use]
    pub fn all() -> [Self; 6] {
        [
            Self::DeepSeekFlash,
            Self::HyFlash,
            Self::BigPickle,
            Self::MimoFlash,
            Self::Flint,
            Self::NemotronSuper,
        ]
    }

    /// Its id at the provider `opencode`.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::DeepSeekFlash => "deepseek-v4.1-flash-free",
            Self::HyFlash => "hy4-flash-free",
            Self::BigPickle => "big-pickle",
            Self::MimoFlash => "mimo-v2.6-flash-free",
            Self::Flint => "flint-v1.1-free",
            Self::NemotronSuper => "nemotron-3.5-super-vl-free",
        }
    }

    #[must_use]
    pub fn with_id(id: &str) -> Option<Self> {
        Self::all().into_iter().find(|model| model.id() == id)
    }
}
