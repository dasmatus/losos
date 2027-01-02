//! Who uses the manage page: the holder of the manage key, or an admin with
//! a name, a password and an authenticator app. The rules are in
//! `losos-gateway-core`; the admins are in `admins.json` beside the key.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use axum::http::{header, HeaderMap, StatusCode};
use axum::response::Response;
use losos_gateway_core::admins::Admins;
use losos_gateway_core::asks::Asks;
use losos_gateway_core::door::Door;
use losos_gateway_core::refusal::Refusal;
use losos_people_core::random::{NoRandom, Random};
use miette::{Context, IntoDiagnostic, Result};
use ring::rand::SecureRandom;

use super::first_start::FirstStart;
use super::plain;
use crate::action::Action;
use crate::fsutil;

/// Who asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::server::manage) enum Who {
    /// The holder of the manage key.
    Key,
    Admin(String),
}

impl Who {
    /// The name that the admins' list and each box's log keep.
    pub(in crate::server::manage) fn name(&self) -> &str {
        match self {
            Self::Key => "manage-key",
            Self::Admin(name) => name,
        }
    }
}

/// Bytes from the operating system.
pub(super) struct System;

impl Random for System {
    fn fill(&self, bytes: &mut [u8]) -> Result<(), NoRandom> {
        let random = ring::rand::SystemRandom::new();
        random.fill(bytes).map_err(|_| NoRandom)
    }
}

/// The admins, their file and their sign-ins.
pub(in crate::server::manage) struct Staff {
    file: PathBuf,
    admins: tokio::sync::Mutex<Admins>,
    door: Mutex<Door>,
    /// What boxes are asked to approve now.
    asks: Mutex<Asks>,
    /// The setup, while there is no admin.
    first: FirstStart,
    /// Passwords hashed at once: each takes 64 MiB.
    hashing: tokio::sync::Semaphore,
}

impl Staff {
    /// Read the admins, or start with none when there is no file yet.
    ///
    /// # Errors
    /// The file cannot be read, or is not one this edge wrote.
    pub(super) fn load(file: &Path) -> Result<Self> {
        let admins = match std::fs::read(file) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .into_diagnostic()
                .wrap_err_with(|| format!("read {}", file.display()))?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Admins::default(),
            Err(error) => {
                return Err(error)
                    .into_diagnostic()
                    .wrap_err_with(|| format!("read {}", file.display()))
            }
        };
        let first = FirstStart::load(&file.with_file_name("setup-code"), admins.is_empty())?;
        Ok(Self {
            first,
            file: file.to_path_buf(),
            admins: tokio::sync::Mutex::new(admins),
            door: Mutex::new(Door::default()),
            asks: Mutex::new(Asks::default()),
            hashing: tokio::sync::Semaphore::new(2),
        })
    }

    pub(super) fn door(&self) -> MutexGuard<'_, Door> {
        self.door.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn asks(&self) -> MutexGuard<'_, Asks> {
        self.asks.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn first(&self) -> &FirstStart {
        &self.first
    }

    pub(super) fn admins(&self) -> &tokio::sync::Mutex<Admins> {
        &self.admins
    }

    /// The token a page sent.
    pub(super) fn bearer(headers: &HeaderMap) -> Option<&str> {
        let sent = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
        let (scheme, token) = sent.split_once(' ')?;
        scheme
            .eq_ignore_ascii_case("bearer")
            .then_some(token.trim())
    }

    /// Hash or check a password off the async threads, two at a time.
    pub(super) async fn slow<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> Result<T, Response> {
        let busy = || plain(StatusCode::SERVICE_UNAVAILABLE, "busy; try again");
        let _permit = self.hashing.try_acquire().map_err(|_| busy())?;
        let done = tokio::task::spawn_blocking(work).await;
        done.map_err(|_| busy())
    }

    /// Change the admins: written down first, then in effect.
    pub(super) async fn change<T>(
        &self,
        change: impl FnOnce(&mut Admins) -> Result<T, Refusal>,
    ) -> Result<T, Response> {
        let mut admins = self.admins.lock().await;
        let mut next = admins.clone();
        let made = change(&mut next).map_err(|refused| Self::refused(&refused))?;
        let text = serde_json::to_vec_pretty(&next).unwrap_or_default();
        if let Err(error) = fsutil::atomic_write(&self.file, &text, 0o600).await {
            tracing::error!(target: Action::Serve.target(), "{}: {error}", self.file.display());
            return Err(plain(
                StatusCode::INTERNAL_SERVER_ERROR,
                "the admins could not be written down",
            ));
        }
        *admins = next;
        self.first.follow(admins.is_empty()).await;
        Ok(made)
    }

    /// A refusal for the page. Never 401, which the page reads as its own
    /// session having ended.
    pub(super) fn refused(refusal: &Refusal) -> Response {
        let status = match refusal {
            Refusal::Wrong | Refusal::WrongCode | Refusal::Late => StatusCode::FORBIDDEN,
            Refusal::SetUp => StatusCode::CONFLICT,
            Refusal::Banned => StatusCode::TOO_MANY_REQUESTS,
            Refusal::Unknown(_) | Refusal::NoPerson(_) => StatusCode::NOT_FOUND,
            Refusal::Rule(_) => StatusCode::BAD_REQUEST,
            Refusal::NoRandom => StatusCode::INTERNAL_SERVER_ERROR,
        };
        plain(status, &refusal.to_string())
    }
}
