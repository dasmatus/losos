//! Taking in a box this edge has not seen.

use super::{EnrolledEntry, Enrolment};
use crate::action::Action;
use crate::fsutil;

impl Enrolment {
    /// Record `id` with `hostname` and `token`. Refuses (returns `false`,
    /// writes nothing) when the id is already enrolled: a second first
    /// contact is somebody else, and the first box keeps its name.
    pub(crate) async fn enrol(
        &self,
        id: &str,
        hostname: &str,
        token: &str,
    ) -> std::io::Result<bool> {
        self.insert(id, hostname, token, "on first contact").await
    }

    /// Record a box another gateway of this one's secondary cluster enrolled
    /// (`crate::secondary`), so it is let in here with the token it already
    /// holds. Same rule as [`Enrolment::enrol`]: an id this edge gateway knows is
    /// never overwritten.
    pub(crate) async fn adopt(
        &self,
        id: &str,
        hostname: &str,
        token: &str,
        peer: &str,
    ) -> std::io::Result<bool> {
        self.insert(id, hostname, token, &format!("from peer gateway {peer}"))
            .await
    }

    pub(super) async fn insert(
        &self,
        id: &str,
        hostname: &str,
        token: &str,
        how: &str,
    ) -> std::io::Result<bool> {
        let _guard = self.lock.lock().await;
        let mut file = self.read().await?;
        if file.0.contains_key(id) {
            return Ok(false);
        }
        tokio::fs::create_dir_all(&self.dir).await?;
        let token_path = self.token_path(id);
        fsutil::atomic_write(&token_path, format!("{token}\n").as_bytes(), 0o600).await?;
        file.0.insert(
            id.to_string(),
            EnrolledEntry {
                hostname: hostname.to_string(),
                token_file: token_path.to_string_lossy().into_owned(),
            },
        );
        self.write(&file).await?;
        tracing::info!(
            target: Action::Enrol.target(),
            "enrolled {id} as {hostname} {how}",
        );
        Ok(true)
    }
}
