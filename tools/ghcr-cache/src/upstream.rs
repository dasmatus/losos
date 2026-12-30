//! Whether cache.nixos.org has a path this cache does not hold.

use std::{
    sync::{Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use ghcr_cache_core::{Config, Index};
use reqwest::{Client, StatusCode};
use tokio::sync::Semaphore;

use crate::turns::Turns;

/// Asked only so that the totals can tell a path Nix finds there from one
/// nobody has. No client ever waits for it.
pub(crate) struct Upstream {
    client: Client,
    known: Mutex<Index<bool>>,
    turns: Turns,
    questions: Semaphore,
}

impl Upstream {
    pub(crate) fn new(config: &Config) -> reqwest::Result<Upstream> {
        Ok(Upstream {
            client: Client::builder()
                .user_agent("losos-ghcr-cache")
                .timeout(Duration::from_secs(config.registry_timeout_secs()))
                .build()?,
            known: Mutex::new(Index::new(20_000)),
            turns: Turns::new(64),
            questions: Semaphore::new(4),
        })
    }

    /// True only when it said so: silence leaves the path a miss.
    pub(crate) async fn holds(&self, config: &Config, hash: &str, now: u64) -> bool {
        let (_turn, _question) = (self.turns.take(hash).await, self.questions.acquire().await);
        if let Some(known) = self.known().find(hash, now) {
            return known;
        }
        let question = self.client.head(config.upstream_narinfo(hash)).send();
        let status = question.await.map(|answer| answer.status());
        let held = matches!(status, Ok(StatusCode::OK));
        let keep = match status {
            Ok(StatusCode::OK) => 24 * 60 * 60,
            Ok(StatusCode::NOT_FOUND) => 60 * 60,
            _ => 60,
        };
        self.known().remember(hash, held, now, now + keep);
        held
    }

    fn known(&self) -> MutexGuard<'_, Index<bool>> {
        self.known.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
