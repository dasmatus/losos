//! The errors of the OAuth endpoints, named as RFC 6749, 7009 and 8628
//! name them, with the status each answers with.

/// One error answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// The client is unknown, or its secret is wrong.
    InvalidClient,
    /// A field is missing or malformed.
    InvalidRequest,
    /// The code or token is unknown, used, expired or another client's.
    InvalidGrant,
    /// A scope the client may not ask for.
    InvalidScope,
    /// The client may not use this grant or endpoint.
    UnauthorizedClient,
    /// A grant type nobody may use here.
    UnsupportedGrantType,
    /// The person has not answered yet.
    AuthorizationPending,
    /// The client polls faster than it was told.
    SlowDown,
    /// The person said no, or may not approve.
    AccessDenied,
    /// The device code ran out.
    ExpiredToken,
    /// The service could not read or write its own files.
    ServerError,
}

impl Problem {
    /// The `error` value of the JSON answer.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::InvalidClient => "invalid_client",
            Self::InvalidRequest => "invalid_request",
            Self::InvalidGrant => "invalid_grant",
            Self::InvalidScope => "invalid_scope",
            Self::UnauthorizedClient => "unauthorized_client",
            Self::UnsupportedGrantType => "unsupported_grant_type",
            Self::AuthorizationPending => "authorization_pending",
            Self::SlowDown => "slow_down",
            Self::AccessDenied => "access_denied",
            Self::ExpiredToken => "expired_token",
            Self::ServerError => "server_error",
        }
    }

    /// The HTTP status: 401 for a client that did not authenticate, 500
    /// for the service's own failure, 400 for the rest.
    #[must_use]
    pub fn status(self) -> u16 {
        match self {
            Self::InvalidClient => 401,
            Self::ServerError => 500,
            _ => 400,
        }
    }

    /// Log a store failure and answer [`Problem::ServerError`].
    pub fn logged(error: &anyhow::Error) -> Problem {
        tracing::error!(error = %error, "the OAuth store failed");
        Self::ServerError
    }
}
