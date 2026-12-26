//! Running one environment request on a box and returning its answer.

use std::sync::Arc;
use std::time::{Duration, Instant};

use losos_t3_core::{EnvAnswer, EnvAsk, Frame, Head};
use serde::Serialize;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpStream;
use tokio::time::timeout;

use super::boxes::{Boxes, Place};
use super::door::Limit;
use crate::action::Action;

/// Why an environment request did not produce an answer.
#[derive(Debug, thiserror::Error)]
pub(crate) enum EnvError {
    #[error("this box is not listed for T3 Code")]
    NotListed,
    #[error("no such T3 Code box: {0}")]
    UnknownBox(String),
    #[error("no T3 Code box is connected to this edge")]
    NoneConnected,
    #[error("no T3 Code box answered")]
    NoneAnswered,
    #[error("{0}")]
    BadRequest(String),
    #[error("the T3 Code box did not answer in time")]
    TimedOut,
    #[error("{0}")]
    Protocol(String),
}

/// The box that ran the request and what its environment did.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct EnvReply {
    #[serde(rename = "box")]
    host: String,
    answer: EnvAnswer,
}

impl EnvReply {
    fn new(host: impl Into<String>, answer: EnvAnswer) -> Self {
        Self {
            host: host.into(),
            answer,
        }
    }

    /// Which box ran it.
    pub(crate) fn host(&self) -> &str {
        &self.host
    }

    /// What the box's environment did.
    pub(crate) fn answer(&self) -> &EnvAnswer {
        &self.answer
    }
}

/// Reaches a listed box's worker and carries one environment request.
pub(crate) struct EnvBridge;

impl EnvBridge {
    /// Check the caller and request, pick or pin a box, and exchange one frame.
    ///
    /// # Errors
    /// The caller is not listed, the request is invalid, no box answers, or
    /// the worker's reply does not arrive or does not read.
    pub(crate) async fn run(
        boxes: &Arc<Boxes>,
        caller: &str,
        target: Option<&str>,
        key: &str,
        ask: EnvAsk,
    ) -> Result<EnvReply, EnvError> {
        if !boxes.is_listed(caller) {
            return Err(EnvError::NotListed);
        }
        ask.validate()
            .map_err(|error| EnvError::BadRequest(error.to_string()))?;
        let (place, worker) = match target {
            Some(host) => Self::pinned(boxes, host).await?,
            None => Self::balanced(boxes, key).await?,
        };
        let answer = Self::exchange(worker, ask).await?;
        Ok(EnvReply::new(place.host(), answer))
    }

    async fn pinned(boxes: &Arc<Boxes>, host: &str) -> Result<(Place, TcpStream), EnvError> {
        if !boxes.is_listed(host) {
            return Err(EnvError::UnknownBox(host.to_string()));
        }
        let Some(place) = boxes.take_host(host) else {
            return Err(EnvError::NoneConnected);
        };
        let dialed = timeout(Limit::DialSeconds.secs(), place.link().dial()).await;
        match dialed {
            Ok(Ok(worker)) => Ok((place, worker)),
            Ok(Err(_)) | Err(_) => Err(EnvError::NoneAnswered),
        }
    }

    async fn balanced(boxes: &Arc<Boxes>, key: &str) -> Result<(Place, TcpStream), EnvError> {
        if !boxes.has_links() {
            return Err(EnvError::NoneConnected);
        }
        let mut tried = Vec::new();
        while let Some(place) = boxes.take(key, &tried, Instant::now()) {
            let why = match timeout(Limit::DialSeconds.secs(), place.link().dial()).await {
                Ok(Ok(worker)) => return Ok((place, worker)),
                Ok(Err(why)) => why.to_string(),
                Err(_) => "no answer in time".to_string(),
            };
            tracing::warn!(target: Action::T3Code.target(), "passing over {}: {why}", place.host());
            tried.push(place.host().to_string());
        }
        Err(EnvError::NoneAnswered)
    }

    async fn exchange(mut worker: TcpStream, ask: EnvAsk) -> Result<EnvAnswer, EnvError> {
        let budget = Duration::from_secs(u64::from(ask.timeout_secs()) + 15);
        let frame = Frame::EnvAsk(ask)
            .write()
            .map_err(|error| EnvError::Protocol(error.to_string()))?;
        worker
            .write_all(&frame)
            .await
            .map_err(|error| EnvError::Protocol(error.to_string()))?;
        let reply = timeout(budget, Self::read_frame(&mut worker))
            .await
            .map_err(|_| EnvError::TimedOut)??;
        match reply {
            Frame::EnvAnswer(answer) => Ok(answer),
            Frame::Failed(message) => Ok(EnvAnswer::Error { message }),
            _ => Err(EnvError::Protocol(
                "the worker answered with an unexpected frame".to_string(),
            )),
        }
    }

    async fn read_frame(worker: &mut TcpStream) -> Result<Frame, EnvError> {
        let mut head = [0_u8; 5];
        worker
            .read_exact(&mut head)
            .await
            .map_err(|error| EnvError::Protocol(error.to_string()))?;
        let head = Head::read(head).map_err(|error| EnvError::Protocol(error.to_string()))?;
        let mut body = vec![0_u8; head.length()];
        worker
            .read_exact(&mut body)
            .await
            .map_err(|error| EnvError::Protocol(error.to_string()))?;
        head.frame(&body)
            .map_err(|error| EnvError::Protocol(error.to_string()))
    }
}
