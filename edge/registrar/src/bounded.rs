//! Reading another machine's answer without letting it choose how much
//! memory that takes.

/// How much of an answer is read, per kind of answer, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AnswerLimit {
    /// `GET /tunnel-pin`: one line.
    Pin = 1024,
    /// A heartbeat's answer: this box's addresses, names and standbys.
    Heartbeat = 128 * 1024,
    /// A gateway's view of its cluster: at most 64 boxes or edges.
    Cluster = 256 * 1024,
    /// `POST /relay`: 64 boxes with every custom domain each may have.
    Relay = 1024 * 1024,
}

/// Why an answer was not read to its end.
#[derive(Debug, thiserror::Error)]
pub(crate) enum BodyFault {
    #[error("the answer is larger than {0} bytes")]
    TooLarge(usize),
    #[error("the answer broke off: {0}")]
    Broken(#[from] reqwest::Error),
    #[error("the answer is not text")]
    NotText,
    #[error("the answer is not the JSON expected: {0}")]
    NotJson(#[from] serde_json::Error),
}

/// An answer's body, read up to a limit.
pub(crate) trait BoundedBody: Sized {
    /// The body's bytes. A longer one is refused by its declared length
    /// before any of it is read, or as soon as it runs over.
    async fn bytes_within(self, limit: AnswerLimit) -> Result<Vec<u8>, BodyFault>;

    /// The body as UTF-8.
    async fn text_within(self, limit: AnswerLimit) -> Result<String, BodyFault> {
        String::from_utf8(self.bytes_within(limit).await?).map_err(|_| BodyFault::NotText)
    }

    /// The body parsed as JSON.
    async fn json_within<T: serde::de::DeserializeOwned>(
        self,
        limit: AnswerLimit,
    ) -> Result<T, BodyFault> {
        Ok(serde_json::from_slice(&self.bytes_within(limit).await?)?)
    }
}

impl BoundedBody for reqwest::Response {
    async fn bytes_within(mut self, limit: AnswerLimit) -> Result<Vec<u8>, BodyFault> {
        let most = limit as usize;
        if self.content_length().is_some_and(|len| len > most as u64) {
            return Err(BodyFault::TooLarge(most));
        }
        let mut body = Vec::new();
        while let Some(chunk) = self.chunk().await? {
            if body.len() + chunk.len() > most {
                return Err(BodyFault::TooLarge(most));
            }
            body.extend_from_slice(&chunk);
        }
        Ok(body)
    }
}

#[cfg(test)]
mod tests;
