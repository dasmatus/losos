//! What this box tells its edge about hivemind, and what it does with the
//! answer. Every few seconds it writes `edge.json` (its key's
//! fingerprint, whether it is a standby, its paired boxes' fingerprints),
//! which the heartbeat carries; while the edge thinks this box busy, the
//! heartbeat writes back `candidates`, and each homed person goes to them.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use turso::Value;

use crate::hex::Hex;
use crate::index::{Index, IndexError};
use crate::public::PublicBytes;
use crate::service::Service;

/// How often the files are read and written.
#[derive(Debug, Clone, Copy)]
enum Pace {
    Beat,
}

impl Pace {
    fn duration(self) -> Duration {
        match self {
            Self::Beat => Duration::from_secs(15),
        }
    }
}

/// A box's key as the edge knows it: hex of the BLAKE3 hash of its
/// encoded hybrid public key, the same on both ends of a pairing.
pub struct Fingerprint;

impl Fingerprint {
    #[must_use]
    pub fn of(public: &[u8]) -> String {
        Hex::encode(blake3::hash(public).as_bytes())
    }
}

impl Index {
    /// The people whose home this box is.
    ///
    /// # Errors
    /// Turso's.
    pub async fn homed(&self) -> Result<Vec<String>, IndexError> {
        let conn = self.conn.lock().await;
        let mut rows = conn
            .query("SELECT person FROM people WHERE role = 'home'", ())
            .await?;
        let mut out = Vec::new();
        while let Some(row) = rows.next().await? {
            if let Value::Text(person) = row.get_value(0)? {
                out.push(person);
            }
        }
        Ok(out)
    }
}

impl Service {
    /// Keep `dir`'s `edge.json` current, this box's certificates with its
    /// paired boxes, and hand homed people to the candidates the edge
    /// names, once for each new set of them.
    pub async fn follow_edge(self: Arc<Self>, dir: PathBuf) {
        let mut handed: Vec<String> = Vec::new();
        let mut shared = HashMap::new();
        loop {
            self.share_certs(&mut shared).await;
            if let Err(e) = self.publish(&dir).await {
                eprintln!("<4>hivemind: edge.json not written: {e}");
            }
            let wanted = self.candidates_named(&dir).await;
            if wanted != handed {
                if !wanted.is_empty() {
                    self.hand_over(&wanted).await;
                }
                handed = wanted;
            }
            tokio::time::sleep(Pace::Beat.duration()).await;
        }
    }

    /// The document the heartbeat sends: hex only, so written by hand.
    async fn edge_document(&self) -> String {
        let key = Fingerprint::of(&PublicBytes::encode(&self.signer.public()));
        let peers = self.index.peers().await.unwrap_or_default();
        let peers: Vec<String> = peers
            .iter()
            .map(|p| format!("\"{}\"", Fingerprint::of(&p.public)))
            .collect();
        format!(
            "{{\"key\":\"{key}\",\"standby\":{},\"peers\":[{}]}}\n",
            self.standby,
            peers.join(",")
        )
    }

    async fn publish(&self, dir: &Path) -> std::io::Result<()> {
        let text = self.edge_document().await;
        let path = dir.join("edge.json");
        if tokio::fs::read_to_string(&path).await.ok().as_deref() == Some(text.as_str()) {
            return Ok(());
        }
        let staged = dir.join(".edge.json.new");
        tokio::fs::write(&staged, text).await?;
        tokio::fs::rename(&staged, &path).await
    }

    /// The paired boxes behind the fingerprints in `dir`'s `candidates`.
    async fn candidates_named(&self, dir: &Path) -> Vec<String> {
        let text = tokio::fs::read_to_string(dir.join("candidates"))
            .await
            .unwrap_or_default();
        let peers = self.index.peers().await.unwrap_or_default();
        let mut names: Vec<String> = text
            .lines()
            .filter_map(|key| {
                let peer = peers
                    .iter()
                    .find(|p| Fingerprint::of(&p.public) == key.trim());
                peer.map(|p| p.name.clone())
            })
            .collect();
        names.sort();
        names.dedup();
        names
    }

    async fn hand_over(&self, to: &[String]) {
        for person in self.index.homed().await.unwrap_or_default() {
            if let Err(e) = self.push(&person, to).await {
                eprintln!("<4>hivemind: {person} not handed to {to:?}: {e:?}");
            }
        }
    }
}
