//! What this box asks of paired boxes: open a link, hand a person's
//! head to the edge's candidates while busy, tell the ones a person did
//! not sign in on to drop their copy, and fetch missing objects.

use losos_hivemind::{Error, ObjectId};
use tokio::net::TcpStream;
use tokio_tungstenite::MaybeTlsStream;

use crate::frames::Frame;
use crate::link::{Me, Session};
use crate::pool::Path;
use crate::public::PublicBytes;
use crate::service::Service;

/// An open link this box dialled.
pub type Dialled = Session<MaybeTlsStream<TcpStream>>;

impl Service {
    /// Open a link to the paired box `name`.
    ///
    /// # Errors
    /// [`Error::WrongId`] for an unpaired box or a wrong key;
    /// [`Error::Malformed`] when it cannot be reached.
    pub async fn dial(&self, name: &str) -> Result<Dialled, Error> {
        self.dial_at(name, Path::Link).await
    }

    pub(crate) async fn dial_at(&self, name: &str, path: Path) -> Result<Dialled, Error> {
        let known = self.reached(path).await.map_err(|_| Error::Storage)?;
        let peer = known.into_iter().find(|peer| *peer.name() == name);
        let peer = peer.ok_or(Error::WrongId)?;
        let pinned = PublicBytes::decode(peer.public())?;
        let (ws, _) = tokio_tungstenite::connect_async(format!("{}{}", peer.url(), path.word()))
            .await
            .map_err(|_| Error::Malformed)?;
        let me = Me::new(self.name(), self.signer());
        Session::dial(ws, &me, name, &pinned).await
    }

    /// Send `person`'s head to each box in `to` and remember them as
    /// candidates. Objects follow lazily, as each one asks.
    ///
    /// # Errors
    /// [`Error::Missing`] when this box is not the person's home.
    pub async fn push(&self, person: &str, to: &[String]) -> Result<(), Error> {
        let head = self.home_head(person).await?;
        for name in to {
            let mut link = self.dial(name).await?;
            link.send(&Frame::Head {
                person: person.into(),
                head: head.clone(),
            })
            .await?;
            self.index()
                .add_candidate(person, name)
                .await
                .map_err(|_| Error::Storage)?;
        }
        Ok(())
    }

    /// `person` signed in on `at`: every other candidate drops its copy.
    /// The names of the boxes told to drop.
    ///
    /// # Errors
    /// [`Error::Storage`] when the index fails.
    pub async fn signed_in(&self, person: &str, at: &str) -> Result<Vec<String>, Error> {
        let mut dropped = Vec::new();
        let held = self
            .index()
            .candidates(person)
            .await
            .map_err(|_| Error::Storage)?;
        for name in held.into_iter().filter(|n| n != at) {
            let mut link = self.dial(&name).await?;
            link.send(&Frame::Drop {
                person: person.into(),
            })
            .await?;
            self.index()
                .drop_candidate(person, &name)
                .await
                .map_err(|_| Error::Storage)?;
            dropped.push(name);
        }
        Ok(dropped)
    }

    /// Ask `link` for `ids`; every sealed object it holds of them.
    ///
    /// # Errors
    /// [`Error::Malformed`] when the link breaks or answers otherwise.
    pub async fn fetch(
        link: &mut Dialled,
        person: &str,
        ids: Vec<ObjectId>,
    ) -> Result<Vec<(ObjectId, Vec<u8>)>, Error> {
        link.send(&Frame::Want {
            person: person.into(),
            ids,
        })
        .await?;
        let mut got = Vec::new();
        loop {
            match link.recv().await? {
                Frame::Objects { objects, .. } if objects.is_empty() => return Ok(got),
                Frame::Objects { objects, .. } => got.extend(objects),
                _ => return Err(Error::Malformed),
            }
        }
    }
}
