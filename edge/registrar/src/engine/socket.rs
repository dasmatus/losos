//! The real sender: HTTP over the daemon's Unix socket.

use std::path::Path;
use std::time::Duration;

use super::{Ask, Engine, EngineError, Reply};

/// The mesh daemon at its socket.
#[derive(Debug, Clone)]
pub struct Socket {
    client: reqwest::Client,
}

impl Socket {
    /// A client that only ever dials `path`.
    ///
    /// # Errors
    /// The HTTP client cannot be built.
    pub fn at(path: &Path) -> Result<Self, EngineError> {
        // No kept connection: the daemon restarts under the registrar, and
        // a call on a socket it left behind would fail once for nothing.
        let client = reqwest::Client::builder()
            .pool_max_idle_per_host(0)
            .unix_socket(path)
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|why| EngineError::Unreachable(why.to_string()))?;
        Ok(Self { client })
    }

    /// Read the answer up to the call's cap, a chunk at a time.
    async fn read(mut answer: reqwest::Response, ask: &Ask) -> Result<Vec<u8>, EngineError> {
        let mut body = Vec::new();
        while let Some(chunk) = answer
            .chunk()
            .await
            .map_err(|why| EngineError::Unreachable(why.to_string()))?
        {
            let room = ask.cap - body.len();
            if chunk.len() > room {
                if !ask.cut {
                    return Err(EngineError::TooLong(ask.cap));
                }
                body.extend_from_slice(&chunk[..room]);
                break;
            }
            body.extend_from_slice(&chunk);
        }
        Ok(body)
    }
}

impl Engine for Socket {
    async fn send(&self, ask: Ask) -> Result<Reply, EngineError> {
        // The host is a word Docker ignores; the socket is where it goes.
        let mut request = self
            .client
            .request(ask.method.clone(), format!("http://docker{}", ask.path));
        if let Some(body) = &ask.body {
            request = request.json(body);
        }
        let answer = request
            .send()
            .await
            .map_err(|why| EngineError::Unreachable(why.to_string()))?;
        let status = answer.status().as_u16();
        let body = Self::read(answer, &ask).await?;
        Ok(Reply { status, body })
    }
}
