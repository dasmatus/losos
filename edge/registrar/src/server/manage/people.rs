//! The people of every box joined to this gateway. They are in `people.json`
//! beside the manage key (`losos_gateway_core::roster`), and each box takes
//! the whole set over ([`keeper`]). A person who owns a box keeps their
//! account on it as it is; the box sees to that.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use axum::http::StatusCode;
use axum::response::Response;
use losos_gateway_core::refusal::Refusal;
use losos_gateway_core::roster::Roster;
use miette::{Context, IntoDiagnostic, Result};
use serde_json::{json, Value};

use super::staff::{Staff, Who};
use super::{plain, AppState, Manage};
use crate::action::Action;
use crate::fsutil;

mod keeper;
mod routes;
mod rules;
use keeper::Seen;
pub(super) use routes::PeopleRoutes;

/// The people, their file, and what each box last said about its own.
pub(super) struct Crew {
    file: PathBuf,
    roster: tokio::sync::Mutex<Roster>,
    seen: Mutex<BTreeMap<String, Seen>>,
}

impl Crew {
    /// Read the people, or start with none when there is no file yet.
    ///
    /// # Errors
    /// The file cannot be read, or is not one this edge wrote.
    pub(super) fn load(file: &Path) -> Result<Self> {
        let roster = match std::fs::read(file) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .into_diagnostic()
                .wrap_err_with(|| format!("read {}", file.display()))?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Roster::default(),
            Err(error) => {
                return Err(error)
                    .into_diagnostic()
                    .wrap_err_with(|| format!("read {}", file.display()))
            }
        };
        Ok(Self {
            file: file.to_path_buf(),
            roster: tokio::sync::Mutex::new(roster),
            seen: Mutex::new(BTreeMap::new()),
        })
    }

    fn with_seen<T>(&self, read: impl FnOnce(&mut BTreeMap<String, Seen>) -> T) -> T {
        read(&mut self.seen.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// What each box last said about its people.
    fn docs(&self) -> BTreeMap<String, Value> {
        self.with_seen(|seen| {
            let doc = |(id, seen): (&String, &Seen)| (id.clone(), seen.doc().clone());
            seen.iter().map(doc).collect()
        })
    }

    /// Change the people: written down first, then in effect.
    async fn change<T>(
        &self,
        who: &Who,
        change: impl FnOnce(&mut Roster) -> Result<T, Refusal>,
    ) -> Result<T, Response> {
        let mut roster = self.roster.lock().await;
        let mut next = roster.clone();
        let made = change(&mut next).map_err(|refused| Staff::refused(&refused))?;
        next.signed(who.name());
        let text = serde_json::to_vec_pretty(&next).unwrap_or_default();
        if let Err(error) = fsutil::atomic_write(&self.file, &text, 0o600).await {
            tracing::error!(target: Action::Serve.target(), "{}: {error}", self.file.display());
            return Err(plain(
                StatusCode::INTERNAL_SERVER_ERROR,
                "the people could not be written down",
            ));
        }
        *roster = next;
        Ok(made)
    }

    /// The page's document, with how far each box is.
    async fn document(&self, st: &AppState, manage: &Manage) -> Value {
        let mut page = self.roster.lock().await.page(&self.docs());
        let ttl = st.opts.heartbeat_ttl();
        page["boxes"] = self.with_seen(|seen| {
            seen.iter()
                .map(|(id, seen)| {
                    let mut row = seen.row(manage.is_managed(id, ttl));
                    row["id"] = json!(id);
                    row
                })
                .collect()
        });
        page
    }
}
