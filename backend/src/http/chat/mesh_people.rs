//! The people of the boxes paired with this one, for the field that shares a
//! repository. Each box tells the paired ones who is on it, over the link
//! hivemind keeps between them ([`MeshFolder::say`]); a box that is not
//! paired hears nothing. The rules are [`Roster`]'s.

use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use actix_web::web;
use losos_documents_core::contacts::{Neighbour, Roster};

use crate::http::chat::contacts::ContactPicker;
use crate::http::Api;
use crate::mesh_folder::MeshFolder;

/// What the paired boxes said last.
pub(in crate::http) struct MeshPeople {
    folder: Option<MeshFolder>,
    heard: Mutex<Vec<Neighbour>>,
}

impl MeshPeople {
    /// The variable modules/hivemind.nix sets to hivemind's control socket.
    fn socket_var() -> &'static str {
        "LOSOS_PEOPLE_HIVEMIND"
    }

    /// How long between two rounds.
    fn every() -> Duration {
        Duration::from_secs(30)
    }

    /// Off where hivemind does not run.
    pub(in crate::http) fn from_env() -> Self {
        let folder = std::env::var_os(Self::socket_var()).map(|socket| {
            MeshFolder::named(socket, "losos people folder v1", "losos people key v1")
        });
        Self {
            folder,
            heard: Mutex::default(),
        }
    }

    /// Everyone the paired boxes named.
    pub(in crate::http) fn everyone(&self) -> Vec<Neighbour> {
        self.heard
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Say who is here and hear who is there, on a thread of its own for the
    /// life of the daemon.
    pub(in crate::http) fn start(api: web::Data<Api>) {
        if api.mesh_people.folder.is_none() {
            return;
        }
        std::thread::spawn(move || {
            let mut trouble = String::new();
            loop {
                let now = match Self::round(&api) {
                    Ok(()) => String::new(),
                    Err(e) => format!("{e:#}"),
                };
                if now != trouble && !now.is_empty() {
                    tracing::info!(error = %now, "the paired boxes' people could not be heard");
                }
                trouble = now;
                std::thread::sleep(Self::every());
            }
        });
    }

    fn round(api: &Api) -> anyhow::Result<()> {
        let Some(folder) = &api.mesh_people.folder else {
            return Ok(());
        };
        let own = api.chat.live().then(|| api.chat.server_name()).flatten();
        folder.say(&Roster::of(own, &ContactPicker::contacts_neighbours(api)).word())?;
        let words = folder.hear()?;
        let heard = Roster::heard(own, words.iter().map(|word| word.text().as_str()));
        *api.mesh_people
            .heard
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = heard;
        Ok(())
    }
}
