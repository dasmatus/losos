//! Why a call to the engine failed.

/// A failed call to the mesh's Docker.
#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    /// The socket does not answer, or the answer broke off.
    #[error("the mesh's Docker does not answer: {0}")]
    Unreachable(String),
    /// Docker said no, in its own words.
    #[error("{call}: {status}: {said}")]
    Refused {
        call: String,
        status: u16,
        said: String,
    },
    /// The answer is longer than the call allows.
    #[error("the mesh's Docker answered with more than {0} bytes")]
    TooLong(usize),
    /// The answer is not the JSON the Engine API documents.
    #[error("the mesh's Docker gave an answer that makes no sense: {0}")]
    Nonsense(String),
}

impl EngineError {
    /// Whether the thing asked about is not there.
    #[must_use]
    pub fn is_gone(&self) -> bool {
        matches!(self, Self::Refused { status: 404, .. })
    }

    /// Whether what was to be made is there already.
    #[must_use]
    pub fn is_taken(&self) -> bool {
        matches!(self, Self::Refused { status: 409, .. })
    }
}

impl From<EngineError> for crate::error::ApiError {
    /// The caller hears that the mesh does not answer; the rest is logged.
    fn from(why: EngineError) -> Self {
        Self::KubeApi(why.to_string())
    }
}
