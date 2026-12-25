//! Answering a box that unlocks its disk.

use super::super::AppState;
use super::{answer, tang};
use crate::tang::{Request, TangError};
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::response::Response;

/// Answering a box that unlocks its disk.
pub(super) struct Recover;

impl Recover {
    pub(super) async fn rec(
        State(st): State<AppState>,
        Path((id, kid)): Path<(String, String)>,
        body: Bytes,
    ) -> Result<Response, TangError> {
        Ok(answer(
            tang(&st)?
                .serve(&id, Request::Rec(kid, body.to_vec()))
                .await?,
        ))
    }
}
