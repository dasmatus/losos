//! The boxes this one is paired with: each one's name, its hybrid key
//! pinned at pairing, and the address its link answers on.

use turso::Value;

use crate::index::{Index, IndexError};

pub use losos_hivemind_server_core::peer::Peer;

impl Index {
    /// Pin `peer`'s key and address, replacing any earlier pairing. A write
    /// that meets another in flight is tried again, so a pairing is never
    /// kept on one side only.
    /// # Errors
    /// Turso's, once the tries run out.
    pub async fn pair(&self, peer: &Peer) -> Result<(), IndexError> {
        let mut tries = 0;
        loop {
            match self.pin(peer).await {
                Err(e) if tries < 40 => {
                    tries += 1;
                    eprintln!("<5>hivemind: pinning {} waits ({e:?})", peer.name());
                    tokio::time::sleep(std::time::Duration::from_millis(250)).await;
                }
                done => return done,
            }
        }
    }

    async fn pin(&self, peer: &Peer) -> Result<(), IndexError> {
        let sql = "INSERT INTO peers (box, public, url) VALUES (?1, ?2, ?3) \
                   ON CONFLICT(box) DO UPDATE SET public = ?2, url = ?3";
        self.conn()
            .lock()
            .await
            .execute(
                sql,
                (
                    peer.name().as_str(),
                    peer.public().clone(),
                    peer.url().as_str(),
                ),
            )
            .await?;
        Ok(())
    }

    /// The paired box `name`, if paired.
    ///
    /// # Errors
    /// Turso's.
    pub async fn peer(&self, name: &str) -> Result<Option<Peer>, IndexError> {
        Ok(self.peers().await?.into_iter().find(|p| *p.name() == name))
    }

    /// Every paired box.
    ///
    /// # Errors
    /// Turso's.
    pub async fn peers(&self) -> Result<Vec<Peer>, IndexError> {
        let conn = self.conn().lock().await;
        let mut rows = conn.query("SELECT box, public, url FROM peers", ()).await?;
        let mut out = Vec::new();
        while let Some(row) = rows.next().await? {
            if let (Value::Text(name), Value::Blob(public), Value::Text(url)) =
                (row.get_value(0)?, row.get_value(1)?, row.get_value(2)?)
            {
                out.push(Peer::build().name(name).public(public).url(url).done());
            }
        }
        Ok(out)
    }
}
