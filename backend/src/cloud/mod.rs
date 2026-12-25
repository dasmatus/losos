//! LosOS Cloud: the owner's files, and the people's on the box, served by
//! the `losos-cloud` binary.
//!
//! [`store`] keeps the files and the table that gives each one a stable id
//! and an `ETag`. The rest are ways in: `WebDAV` ([`dav`]) for file managers
//! and the sync apps, the parts of the app API those apps need to sign in and
//! find their way ([`nc`]), and the JSON API the web app at `/cloud/` uses
//! ([`api`]). [`server`] puts them on one listener.

pub mod api;
pub mod auth;
pub mod boards;
pub mod caldav;
pub mod calendar;
pub mod collab;
pub mod contacts;
pub(crate) mod convert;
pub mod dav;
mod device_password;
pub mod extensions;
pub mod graph;
pub mod mesh;
pub mod nc;
pub mod notes;
pub mod office;
pub mod office_text;
pub mod pdf;
pub mod photos;
pub mod pim;
pub mod preview;
pub mod search;
pub mod server;
pub mod share;
pub mod store;
pub(crate) mod tables;
pub mod util;
pub mod watch;
pub mod webcal;
pub mod xml;

use store::{Entry, Store, StoreError};
use tokio::sync::broadcast;

/// What the server is told at start.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(with(knowledge_bases), build)]
pub struct Config {
    /// The name the apps show for the server.
    product: String,
    /// Days a deleted file stays in the trash bin.
    trash_days: i64,
    /// Folders may be published as knowledge bases: the box shares and has
    /// joined a mesh (`notes::kb`).
    knowledge_bases: bool,
    /// The socket of the fetcher that reads subscribed calendars
    /// (`webcal`); `None` runs curl in this process, for tests.
    webcal_socket: Option<std::path::PathBuf>,
    /// The PDF maker's socket (`pdf::print`); `None` makes no PDFs.
    pdf_socket: Option<std::path::PathBuf>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            product: "LosOS Cloud".into(),
            trash_days: 30,
            knowledge_bases: false,
            webcal_socket: None,
            pdf_socket: None,
        }
    }
}

/// A file changed, through any door.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changed {
    owner: String,
    file_id: i64,
    etag: String,
}

#[derive(losos_fields::Fields)]
#[fields(get(store, auth, office))]
pub struct Cloud {
    store: Store,
    auth: auth::Auth,
    locks: dav::Locks,
    config: Config,
    /// What each note says about itself, read once per version.
    notes: notes::Cache,
    changes: broadcast::Sender<Changed>,
    /// Sharing with people on other boxes and editing together, once
    /// [`mesh::start`] has run.
    mesh: std::sync::OnceLock<std::sync::Arc<mesh::Mesh>>,
    /// Native LosOS Office capabilities and open/import routing.
    office: std::sync::OnceLock<std::sync::Arc<crate::office::actix::Sessions>>,
}

impl Cloud {
    /// # Errors
    /// When the work it names fails; the error says why.
    pub fn open(root: &std::path::Path, config: Config) -> Result<Cloud, StoreError> {
        let store = Store::open(root)?;
        let auth = auth::Auth::new(&store)?;
        store.with_db(|db| Ok(db.execute_batch(dav::PROPS_SCHEMA)?))?;
        extensions::init(&store)?;
        pim::init(&store)?;
        boards::init(&store)?;
        calendar::init(&store)?;
        let (changes, _) = broadcast::channel(256);
        Ok(Cloud {
            store,
            auth,
            locks: dav::Locks::default(),
            config,
            notes: notes::Cache::default(),
            changes,
            mesh: std::sync::OnceLock::new(),
            office: std::sync::OnceLock::new(),
        })
    }

    /// Tell whoever listens that a file has new content.
    pub fn changed(&self, owner: &str, e: &Entry) {
        let _ = self.changes.send(Changed {
            owner: owner.to_owned(),
            file_id: e.id(),
            etag: e.etag().clone(),
        });
    }

    /// Hear about every file that gets new content from now on.
    pub fn subscribe(&self) -> broadcast::Receiver<Changed> {
        self.changes.subscribe()
    }

    /// The periodic chores: unfinished uploads, old trash.
    pub fn housekeeping(&self) {
        dav::Chunks::sweep_uploads(self);
        if let Ok(owners) = self.store.owners() {
            for o in owners {
                if let Err(e) = self.store.expire_trash(&o, self.config.trash_days) {
                    tracing::warn!("cloud: trash of {o}: {e}");
                }
            }
        }
    }
}

/// Set a file's mtime and tell the listeners.
pub(crate) fn set_mtime(
    cloud: &Cloud,
    owner: &str,
    path: &str,
    mtime: i64,
) -> Result<Entry, StoreError> {
    let e = cloud.store.set_mtime(owner, path, mtime)?;
    cloud.changed(owner, &e);
    Ok(e)
}
