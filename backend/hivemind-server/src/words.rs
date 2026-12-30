//! What a box itself says to the boxes paired with it: lososd leaves one
//! word per topic, and a paired box asks for it over the link. The link
//! opens only for the key pinned at pairing, so a word comes from the box
//! it is heard from. In a shared folder anyone may write under any name.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use losos_hivemind::Error;

use crate::frames::Frame;
use crate::hex::Hex;
use crate::service::Service;

/// What bounds a word.
#[derive(Debug, Clone, Copy)]
#[repr(usize)]
enum Most {
    /// The bytes of one word.
    Bytes = 64 * 1024,
    /// How long one box may take to answer.
    Seconds = 10,
}

/// This box's words by topic. They are kept in memory: lososd says them
/// again within seconds of a restart.
#[derive(Debug, Default)]
pub struct Words {
    said: Mutex<HashMap<String, Vec<u8>>>,
}

impl Words {
    /// Say `body` about `topic` from now on; an empty one takes it back.
    ///
    /// # Errors
    /// [`Error::Malformed`] when it is too long to send.
    pub fn say(&self, topic: String, body: Vec<u8>) -> Result<(), Error> {
        if body.len() > Most::Bytes as usize {
            return Err(Error::Malformed);
        }
        let mut said = self.said.lock().unwrap_or_else(PoisonError::into_inner);
        if body.is_empty() {
            said.remove(&topic);
        } else {
            said.insert(topic, body);
        }
        Ok(())
    }

    /// The answer to a paired box that asks about `topic`.
    #[must_use]
    pub fn answer(&self, topic: String) -> Frame {
        let said = self.said.lock().unwrap_or_else(PoisonError::into_inner);
        let body = said.get(&topic).cloned().unwrap_or_default();
        Frame::Word { topic, body }
    }
}

impl Service {
    /// What each paired box says about `topic`, as name and hex pairs. A
    /// box that is away, or says nothing, is left out.
    ///
    /// # Errors
    /// [`Error::Storage`] when the index does not answer.
    pub async fn hear(&self, topic: &str) -> Result<String, Error> {
        let peers = self.index().peers().await.map_err(|_| Error::Storage)?;
        let asked = peers.iter().map(|peer| async {
            let wait = Duration::from_secs(Most::Seconds as u64);
            let word = tokio::time::timeout(wait, self.word_of(peer.name(), topic)).await;
            Some((peer.name().clone(), word.ok()?.ok()?))
        });
        let heard = futures_util::future::join_all(asked).await;
        let words = heard
            .into_iter()
            .flatten()
            .filter(|(_, body)| !body.is_empty())
            .flat_map(|(name, body)| [name, Hex::encode(&body)]);
        Ok(words.collect::<Vec<_>>().join("\t"))
    }

    async fn word_of(&self, peer: &str, topic: &str) -> Result<Vec<u8>, Error> {
        let mut link = self.dial(peer).await?;
        link.send(&Frame::Hear {
            topic: topic.into(),
        })
        .await?;
        match link.recv().await? {
            Frame::Word { topic: about, body }
                if about == topic && body.len() <= Most::Bytes as usize =>
            {
                Ok(body)
            }
            _ => Err(Error::Malformed),
        }
    }
}
