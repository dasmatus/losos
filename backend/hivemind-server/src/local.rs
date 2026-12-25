//! A person's hive on this box, opened for one request with the key
//! their session brought: write a file at home, or read one anywhere,
//! fetching from home only the objects the path needs.

use losos_hivemind::aes::Aes256Gcm;
use losos_hivemind::clock::VersionVector;
use losos_hivemind::{Error, Head, Hive, Kind, Leaf, PersonKey, Scope, Walk};

use crate::control::Open;
use crate::files::FileStore;
use crate::index::Role;
use crate::remote::Dialled;
use crate::service::Service;

impl Service {
    pub(crate) fn hive(&self, open: &Open) -> Hive<FileStore, Aes256Gcm> {
        Hive::build()
            .key(PersonKey::from_master(&open.key()))
            .cipher(Aes256Gcm)
            .store(FileStore::new(self.objects(), open.person()))
            .me(self.me())
            .done()
    }

    pub(crate) async fn here(&self, person: &str) -> Result<Option<(Role, Head)>, Error> {
        let found = self
            .index()
            .person(person)
            .await
            .map_err(|_| Error::Storage)?;
        found
            .map(|(role, head)| Head::decode(&head).map(|h| (role, h)))
            .transpose()
    }

    /// The encoded head of a person whose home this box is.
    ///
    /// # Errors
    /// [`Error::Missing`] when it is not their home.
    pub async fn home_head(&self, person: &str) -> Result<Vec<u8>, Error> {
        match self.here(person).await? {
            Some((Role::Home, head)) => Ok(head.encode()),
            _ => Err(Error::Missing),
        }
    }

    /// Write `body` at the open path on the person's home box, or in this
    /// box's copy of a shared folder; the new root.
    ///
    /// # Errors
    /// [`Error::WrongId`] on a candidate, which takes no writes yet.
    pub async fn write(&self, open: &Open, body: &[u8]) -> Result<[u8; 32], Error> {
        let mut hive = self.hive(open);
        let (role, head) = match self.here(open.person()).await? {
            Some((Role::Candidate, _)) => return Err(Error::WrongId),
            Some((role, head)) => (role, Some(head)),
            None => (Role::Home, None),
        };
        let root = match &head {
            Some(h) => h.root(),
            None => hive.empty_tree()?,
        };
        let id = hive.write_file(body)?;
        let path: Vec<&str> = open.path().iter().map(String::as_str).collect();
        let size = u64::try_from(body.len()).map_err(|_| Error::Malformed)?;
        let leaf = Leaf::Put {
            kind: Kind::File,
            id,
            size,
        };
        let root = hive.change(&root, &path, leaf)?;
        let next = head.map_or_else(
            || Head::new(root, VersionVector::first(self.me())),
            |h| h.advanced(root, self.me()),
        );
        self.index()
            .set_person(open.person(), role, &next.encode())
            .await
            .map_err(|_| Error::Storage)?;
        Ok(root.bytes())
    }

    /// Read the file at the open path; on a candidate, missing objects
    /// come from the person's home box as the walk needs them.
    ///
    /// # Errors
    /// [`Error::Missing`] when the person or the path is not there.
    pub async fn read(&self, open: &Open) -> Result<Vec<u8>, Error> {
        let (role, head) = self.here(open.person()).await?.ok_or(Error::Missing)?;
        let mut hive = self.hive(open);
        let mut walk = Walk::new(head.root(), Scope::Path(open.path().clone()));
        let mut link: Option<Dialled> = None;
        loop {
            let ids = walk.wants(&hive)?;
            if ids.is_empty() {
                break;
            }
            if role != Role::Candidate {
                return Err(Error::Missing);
            }
            if link.is_none() {
                let home = self.index().home_of(open.person()).await;
                let home = home.map_err(|_| Error::Storage)?.ok_or(Error::Missing)?;
                link = Some(self.dial(&home).await?);
            }
            let objects = match link.as_mut() {
                Some(l) => Self::fetch(l, open.person(), ids).await?,
                None => return Err(Error::Missing),
            };
            if objects.is_empty() {
                return Err(Error::Missing);
            }
            for (id, sealed) in objects {
                walk.receive(&mut hive, id, sealed)?;
            }
        }
        let path: Vec<&str> = open.path().iter().map(String::as_str).collect();
        let entry = hive.lookup(&head.root(), &path)?.ok_or(Error::Missing)?;
        hive.read_file(&entry.id())
    }
}
