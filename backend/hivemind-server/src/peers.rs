//! The boxes this one is paired with: each one's name, its hybrid key
//! pinned at pairing, and the address its link answers on.

use turso::Value;

use crate::index::{Index, IndexError};

/// A paired box as the index keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Peer {
    pub name: String,
    pub public: Vec<u8>,
    pub url: String,
}

impl Index {
    /// Pin `peer`'s key and address, replacing any earlier pairing.
    ///
    /// # Errors
    /// Turso's.
    pub async fn pair(&self, peer: &Peer) -> Result<(), IndexError> {
        let sql = "INSERT INTO peers (box, public, url) VALUES (?1, ?2, ?3) \
                   ON CONFLICT(box) DO UPDATE SET public = ?2, url = ?3";
        self.conn
            .execute(
                sql,
                (peer.name.as_str(), peer.public.clone(), peer.url.as_str()),
            )
            .await?;
        Ok(())
    }

    /// The paired box `name`, if paired.
    ///
    /// # Errors
    /// Turso's.
    pub async fn peer(&self, name: &str) -> Result<Option<Peer>, IndexError> {
        Ok(self.peers().await?.into_iter().find(|p| p.name == name))
    }

    /// Every paired box.
    ///
    /// # Errors
    /// Turso's.
    pub async fn peers(&self) -> Result<Vec<Peer>, IndexError> {
        let mut rows = self
            .conn
            .query("SELECT box, public, url FROM peers", ())
            .await?;
        let mut out = Vec::new();
        while let Some(row) = rows.next().await? {
            if let (Value::Text(name), Value::Blob(public), Value::Text(url)) =
                (row.get_value(0)?, row.get_value(1)?, row.get_value(2)?)
            {
                out.push(Peer { name, public, url });
            }
        }
        Ok(out)
    }
}
