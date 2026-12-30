//! One call into a managed box's lososd, through the box's own tunnel.

use axum::body::Bytes;
use axum::http::{header, HeaderValue, Method, StatusCode};
use axum::response::Response;

use super::{box_token, plain, AppState, Manage, Who, BOX_HOST};
use crate::action::Action;

/// A box this edge manages now, and how to reach it.
pub(super) struct ManagedBox<'a> {
    manage: &'a Manage,
    id: &'a str,
    port: u16,
    token: String,
}

/// What the box answered.
pub(super) struct Answer {
    status: StatusCode,
    kind: Option<HeaderValue>,
    body: Bytes,
}

impl Answer {
    pub(super) fn status(&self) -> StatusCode {
        self.status
    }

    /// The JSON body; `null` when it is none.
    pub(super) fn json(&self) -> serde_json::Value {
        serde_json::from_slice(&self.body).unwrap_or_default()
    }

    /// As this edge passes it on.
    pub(super) fn into_response(self) -> Response {
        let mut out = Response::new(axum::body::Body::from(self.body));
        *out.status_mut() = self.status;
        if let Some(kind) = self.kind {
            out.headers_mut().insert(header::CONTENT_TYPE, kind);
        }
        out
    }
}

impl<'a> ManagedBox<'a> {
    /// The box `id`, while it says on its heartbeats that this edge manages
    /// it.
    ///
    /// # Errors
    /// The refusal for the page.
    pub(super) async fn find(
        st: &AppState,
        manage: &'a Manage,
        id: &'a str,
    ) -> Result<Self, Response> {
        if !manage.is_managed(id, st.opts.heartbeat_ttl()) {
            return Err(Self::not_joined());
        }
        let views = st.reg.views().await;
        let port = views
            .iter()
            .find(|view| *view.id() == id)
            .map(crate::config::TenantView::tunnel_port);
        let (Some(port), Some(token)) = (port, box_token(st, id).await) else {
            return Err(plain(StatusCode::NOT_FOUND, "no box by that name"));
        };
        Ok(Self {
            manage,
            id,
            port,
            token,
        })
    }

    fn not_joined() -> Response {
        plain(
            StatusCode::FORBIDDEN,
            "this box is not joined to this edge gateway",
        )
    }

    /// Ask `path` (under `/api/`) with `body`.
    ///
    /// # Errors
    /// The refusal for the page, when the box did not answer.
    pub(super) async fn ask(
        &self,
        method: Method,
        path: &str,
        kind: Option<&HeaderValue>,
        body: Bytes,
        who: Option<&Who>,
    ) -> Result<Answer, Response> {
        let Ok(_permit) = self.manage.relays.try_acquire() else {
            return Err(plain(StatusCode::SERVICE_UNAVAILABLE, "busy; retry later"));
        };
        let url = format!("http://127.0.0.1:{}/api/{path}", self.port);
        let mut request = self
            .manage
            .http
            .request(method.clone(), &url)
            .header(header::HOST, BOX_HOST)
            .header("X-Losos-Edge", &self.token);
        if let Some(kind) = kind {
            request = request.header(header::CONTENT_TYPE, kind);
        }
        // The box writes the name in its log of what this gateway changed.
        if let Some(who) = who {
            request = request.header("X-Losos-Edge-By", who.name());
        }
        if !body.is_empty() {
            request = request.body(body);
        }
        let id = self.id;
        let failed = |error: reqwest::Error, sentence: &str| {
            tracing::warn!(target: Action::Serve.target(), "managed {id}: {error}");
            plain(StatusCode::BAD_GATEWAY, sentence)
        };
        let answer = request
            .send()
            .await
            .map_err(|error| failed(error, "the box did not answer"))?;
        // A 401 from the box means it left this edge since the last
        // heartbeat. Said as a 403, so the page does not read it as its own
        // key failing.
        if answer.status() == StatusCode::UNAUTHORIZED {
            return Err(Self::not_joined());
        }
        let status = answer.status();
        let kind = answer.headers().get(header::CONTENT_TYPE).cloned();
        let body = answer
            .bytes()
            .await
            .map_err(|error| failed(error, "the box stopped answering"))?;
        if method != Method::GET {
            let status = status.as_u16();
            tracing::info!(target: Action::Serve.target(), "managed {id}: {method} /api/{path} -> {status}");
        }
        Ok(Answer { status, kind, body })
    }
}
