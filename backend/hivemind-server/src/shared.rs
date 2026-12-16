//! Folders every paired box holds and writes, such as the mesh's
//! configuration (lososd's autoprovision). Each box keeps its own copy and
//! writes into it; a gather asks every paired box for its head, fetches
//! the objects it does not hold and merges, so writes in different places
//! of the folder all stay. Heads only move when asked for.

use std::time::Duration;

use losos_hivemind::clock::VersionVector;
use losos_hivemind::{BoxNames, Error, Head, Hive, Kind, Scope, Step, Walk};

use crate::control::Open;
use crate::files::FileStore;
use crate::frames::Frame;
use crate::index::Role;
use crate::service::Service;

/// How long one paired box may take to answer a gather.
#[derive(Debug, Clone, Copy)]
#[repr(u64)]
enum Wait {
    Seconds = 10,
}

/// A conflict copy names its writer by id; boxes of a shared folder each
/// write their own place in it, so the name is seldom read.
struct Writers;

impl BoxNames for Writers {
    fn name_of(&self, box_id: u64) -> String {
        format!("{box_id:016x}")
    }
}

impl Service {
    /// Fold every paired box's head of the shared folder into this box's
    /// copy; its root. A paired box that does not answer is left for the
    /// next gather.
    ///
    /// # Errors
    /// [`Error::WrongId`] when the id is a person's hive here.
    pub async fn gather(&self, open: &Open) -> Result<[u8; 32], Error> {
        let mut hive = self.hive(open);
        let mut ours = match self.here(&open.person).await? {
            Some((Role::Shared, head)) => head,
            Some((Role::Home, _)) => return Err(Error::WrongId),
            _ => Head {
                root: hive.empty_tree()?,
                clock: VersionVector::default(),
            },
        };
        let peers = self.index.peers().await.map_err(|_| Error::Storage)?;
        for peer in peers {
            let wait = Duration::from_secs(Wait::Seconds as u64);
            let folded = self.fold(&mut hive, &ours, &open.person, &peer.name);
            match tokio::time::timeout(wait, folded).await {
                Ok(Ok(next)) => ours = next,
                _ => eprintln!("<5>hivemind: {} did not answer a gather", peer.name),
            }
        }
        self.index
            .set_person(&open.person, Role::Shared, &ours.encode())
            .await
            .map_err(|_| Error::Storage)?;
        Ok(ours.root.0)
    }

    async fn fold(
        &self,
        hive: &mut Hive<FileStore, losos_hivemind::aes::Aes256Gcm>,
        ours: &Head,
        folder: &str,
        peer: &str,
    ) -> Result<Head, Error> {
        let mut link = self.dial(peer).await?;
        link.send(&Frame::Ask {
            person: folder.into(),
        })
        .await?;
        let theirs = match link.recv().await? {
            Frame::Head { head, .. } if head.is_empty() => return Ok(ours.clone()),
            Frame::Head { head, .. } => Head::decode(&head)?,
            _ => return Err(Error::Malformed),
        };
        let step = ours.next_step(&theirs);
        if step == Step::Nothing {
            return Ok(ours.clone());
        }
        let mut walk = Walk::new(theirs.root, Scope::Everything);
        loop {
            let ids = walk.wants(hive)?;
            if ids.is_empty() {
                break;
            }
            let objects = Self::fetch(&mut link, folder, ids).await?;
            if objects.is_empty() {
                return Err(Error::Missing);
            }
            for (id, sealed) in objects {
                walk.receive(hive, id, sealed)?;
            }
        }
        Ok(match step {
            Step::Take => theirs,
            _ => Head {
                root: hive.merge_trees(&ours.root, &theirs.root, &Writers)?,
                clock: ours.clock.joined(&theirs.clock),
            },
        })
    }

    /// The live names in the folder at the open path, or at its top when
    /// the path is empty; none when nothing is there yet.
    ///
    /// # Errors
    /// [`Error::Malformed`] when the path names a file.
    pub async fn list(&self, open: &Open) -> Result<Vec<String>, Error> {
        let Some((_, head)) = self.here(&open.person).await? else {
            return Ok(Vec::new());
        };
        let hive = self.hive(open);
        let folder = if open.path.is_empty() {
            head.root
        } else {
            let path: Vec<&str> = open.path.iter().map(String::as_str).collect();
            match hive.lookup(&head.root, &path)? {
                Some(e) if e.kind == Kind::Dir => e.id,
                Some(_) => return Err(Error::Malformed),
                None => return Ok(Vec::new()),
            }
        };
        Ok(hive
            .entries(&folder)?
            .into_iter()
            .filter(|e| !e.deleted)
            .map(|e| e.name)
            .collect())
    }
}
