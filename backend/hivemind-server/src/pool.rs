//! The boxes an edge gateway listed beside this one (`modules/storage-pool`).
//! Nobody typed a code for them, so they reach volumes (`/volume`) and nothing
//! else: no folder, certificate or Swarm key goes over a link with one. A
//! box paired by a code stays a paired one, whatever a gateway says of it.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use losos_hivemind::Error;
use losos_hivemind_server_core::hex::Hex;
use losos_hivemind_server_core::roster::Roster;
use losos_volumes::scope::Guest;
use turso::Value;

use crate::index::{Index, IndexError};
use crate::peers::Peer;
use crate::public::PublicBytes;
use crate::service::Service;

/// What a link between boxes is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Path {
    /// Everything paired boxes do for each other.
    Link,
    /// Copies of volumes.
    Volume,
}

impl Path {
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Link => "/link",
            Self::Volume => "/volume",
        }
    }
}

impl Index {
    /// How long a gateway that no longer answers is still believed.
    fn believed() -> Duration {
        Duration::from_hours(30 * 24)
    }

    fn now() -> i64 {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        now.map_or(0, |now| i64::try_from(now.as_secs()).unwrap_or(i64::MAX))
    }

    /// Put `boxes` in place of what `gateway` listed before, and forget the
    /// gateways that have said nothing for a month.
    ///
    /// # Errors
    /// Turso's; the old list then stays.
    pub async fn set_pool(&self, gateway: &str, boxes: &[Peer]) -> Result<(), IndexError> {
        let now = Self::now();
        if self.is_fresh(gateway, boxes, now).await? {
            return Ok(());
        }
        let conn = self.conn().lock().await;
        let old = now - i64::try_from(Self::believed().as_secs()).unwrap_or(i64::MAX);
        conn.execute("BEGIN", ()).await?;
        let done = async {
            let drop = "DELETE FROM pool WHERE gateway = ?1 OR told < ?2";
            conn.execute(drop, (gateway, old)).await?;
            for one in boxes {
                let add = "INSERT INTO pool (gateway, box, public, url, told) \
                           VALUES (?1, ?2, ?3, ?4, ?5)";
                let (name, url) = (one.name().as_str(), one.url().as_str());
                let row = (gateway, name, one.public().clone(), url, now);
                conn.execute(add, row).await?;
            }
            conn.execute("COMMIT", ()).await
        }
        .await;
        if let Err(error) = done {
            conn.execute("ROLLBACK", ()).await.ok();
            return Err(error.into());
        }
        Ok(())
    }

    /// Whether this very list was written within a day. The gateway repeats
    /// it every minute, and a small box's disk should not.
    async fn is_fresh(&self, gateway: &str, boxes: &[Peer], now: i64) -> Result<bool, IndexError> {
        let conn = self.conn().lock().await;
        let sql = "SELECT box, public, url FROM pool WHERE gateway = ?1 AND told > ?2";
        let mut rows = conn.query(sql, (gateway, now - 86_400)).await?;
        let mut there = Self::listed(&mut rows).await?;
        let mut boxes = boxes.to_vec();
        there.sort_by(|one, two| one.name().cmp(two.name()));
        boxes.sort_by(|one, two| one.name().cmp(two.name()));
        Ok(!boxes.is_empty() && there == boxes)
    }

    /// Every listed box, the newest list first.
    ///
    /// # Errors
    /// Turso's.
    pub async fn pool(&self) -> Result<Vec<Peer>, IndexError> {
        let conn = self.conn().lock().await;
        let sql = "SELECT box, public, url FROM pool ORDER BY told DESC, gateway, box";
        let mut rows = conn.query(sql, ()).await?;
        Self::listed(&mut rows).await
    }

    /// The boxes in `rows`, each name once.
    async fn listed(rows: &mut turso::Rows) -> Result<Vec<Peer>, IndexError> {
        let mut boxes: Vec<Peer> = Vec::new();
        while let Some(row) = rows.next().await? {
            if let (Value::Text(name), Value::Blob(public), Value::Text(url)) =
                (row.get_value(0)?, row.get_value(1)?, row.get_value(2)?)
            {
                if boxes.iter().all(|one| *one.name() != name) {
                    boxes.push(Peer::build().name(name).public(public).url(url).done());
                }
            }
        }
        Ok(boxes)
    }
}

impl Service {
    /// The boxes a link of this kind may be with: the paired ones, and for
    /// volumes the listed ones too.
    pub(crate) async fn reached(&self, path: Path) -> Result<Vec<Peer>, IndexError> {
        let mut known = self.index().peers().await?;
        if path == Path::Volume && self.pooled() {
            let pool = self.index().pool().await?;
            let new = |one: &Peer| {
                one.name() != self.name() && known.iter().all(|there| there.name() != one.name())
            };
            let new: Vec<Peer> = pool.into_iter().filter(new).collect();
            known.extend(new);
        }
        Ok(known)
    }

    /// The box `name` as one that asks about copies.
    pub(crate) async fn guest(&self, name: &str) -> Result<Guest, IndexError> {
        let paired = self.index().peer(name).await?.is_some();
        Ok(Guest::new(name.to_string(), !paired))
    }

    /// This box as its gateway lists it: name, port and public key.
    pub(crate) fn pool_card(&self) -> String {
        let port = self.url().rsplit(':').next().unwrap_or_default();
        let key = Hex::encode(&PublicBytes::encode(&self.signer().public()));
        format!("{}\t{port}\t{key}", self.name())
    }

    pub(crate) async fn list_pool(&self, gateway: &str, boxes: &[Peer]) -> Result<String, Error> {
        let listed = self.index().set_pool(gateway, boxes).await;
        listed.map(|()| String::new()).map_err(|_| Error::Storage)
    }

    /// The boxes that are here by a gateway's list alone, as
    /// [`Service::roster`] tells the paired ones.
    pub(crate) async fn pooled_boxes(&self) -> Result<String, Error> {
        let paired = self.index().peers().await.map_err(|_| Error::Storage)?;
        let mut all = self
            .reached(Path::Volume)
            .await
            .map_err(|_| Error::Storage)?;
        all.retain(|one| paired.iter().all(|there| there.name() != one.name()));
        Ok(Roster::words(all))
    }
}
