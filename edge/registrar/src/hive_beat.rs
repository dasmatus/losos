//! The announcer's half of edge failover (`crate::failover`): what it tells
//! the edge about this box's load and hivemind, and where it keeps the
//! standbys the edge names back while the box is busy.

use std::path::Path;

use crate::failover::Hive;

/// Reading and writing the two files the announcer shares with hivemind.
pub struct HiveBeat;

impl HiveBeat {
    /// The one-minute load per core, in hundredths; `None` when unreadable.
    #[must_use]
    pub fn load() -> Option<u32> {
        let load = crate::idle::current_load()?;
        format!("{:.0}", (load * 100.0).clamp(0.0, 100_000.0))
            .parse()
            .ok()
    }

    /// What hivemind wrote about itself in `file` (`key`, `standby`,
    /// `peers`); `None` without the file or hivemind.
    pub async fn hive(file: Option<&str>) -> Option<Hive> {
        let text = tokio::fs::read_to_string(file?).await.ok()?;
        serde_json::from_str(&text).ok()
    }

    /// Keep the edge's `candidates` from a heartbeat's `body` in `file` for
    /// hivemind, one key per line, rewritten only when it changes.
    ///
    /// # Errors
    /// The file system's.
    pub async fn record_candidates(file: &str, body: Option<&str>) -> std::io::Result<()> {
        let keys: Vec<String> = body
            .and_then(|b| serde_json::from_str::<serde_json::Value>(b).ok())
            .and_then(|v| v.get("candidates").cloned())
            .and_then(|c| serde_json::from_value(c).ok())
            .unwrap_or_default();
        let mut text = String::new();
        for key in keys
            .iter()
            .filter(|k| !k.is_empty() && !k.contains(['\n', '\r']))
        {
            text.push_str(key);
            text.push('\n');
        }
        let path = Path::new(file);
        if tokio::fs::read_to_string(path).await.ok().as_deref() == Some(text.as_str()) {
            return Ok(());
        }
        if let Some(dir) = path.parent() {
            tokio::fs::create_dir_all(dir).await?;
        }
        let tmp = path.with_extension("tmp");
        tokio::fs::write(&tmp, text).await?;
        tokio::fs::rename(&tmp, path).await
    }

    /// Keep the candidates in the answer where `file` says, if anywhere,
    /// and say so in the log when the file system refuses.
    pub async fn keep_candidates(file: Option<&str>, body: Option<&str>) {
        let Some(file) = file else { return };
        if let Err(e) = Self::record_candidates(file, body).await {
            tracing::warn!(target: crate::action::Action::Heartbeat.target(), "could not keep candidates in {file}: {e}");
        }
    }
}
