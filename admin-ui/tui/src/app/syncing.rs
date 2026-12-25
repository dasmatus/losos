//! `losos sync` run by the app itself, where there is no `losos`: phones,
//! Windows and macOS. The session its window holds makes this device's own
//! app password for `LosOS` Cloud, once.

mod phone;

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::computer::{device_name, Credential, Service};
use crate::envelope::{unreachable, Answer, Transport};
use crate::http::{Http, Trust};
use crate::keychain::Keychain;
use crate::problem::{Problem, Result};
use crate::sync::{Folder, Pass, Status, Watch};
use crate::tr;
pub use phone::Phone;

/// What the app keeps to sync with one box.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(build)]
pub struct Kept {
    credential: Credential,
    pin: Option<String>,
    device: String,
}

/// The box as the person signed in in the window.
#[derive(losos_fields::Fields)]
#[fields(build)]
pub struct Window<'a> {
    url: &'a str,
    pin: Option<&'a str>,
    /// The `losos_session` cookie.
    session: &'a str,
}

impl Transport for Window<'_> {
    fn request(&self, method: &str, path: &str, body: Value) -> Result<Answer> {
        let trust = self
            .pin
            .map_or(Trust::Public, |pin| Trust::Pinned(pin.to_string()));
        Http::new(trust)
            .in_session(self.url, self.session, (method, path), &body)
            .map_err(|error| unreachable(self.url, error))
    }
}

/// The app's syncing with the box at `url`.
#[derive(Clone, losos_fields::Fields)]
#[fields(get, build)]
pub struct Syncing {
    url: String,
    folder: Folder,
    keychain: Arc<dyn Keychain + Send + Sync>,
}

impl Syncing {
    fn attributes(&self) -> [(&str, &str); 3] {
        [
            ("service", "losos"),
            ("kind", "app-sync"),
            ("url", &self.url),
        ]
    }

    /// What was kept by [`Syncing::ask`].
    ///
    /// # Errors
    /// When the store cannot be read.
    pub fn kept(&self) -> Result<Option<Kept>> {
        let kept = self.keychain.lookup(&self.attributes())?;
        Ok(kept.and_then(|text| serde_json::from_str(&text).ok()))
    }

    /// Have the box make an app password for `device` and keep it.
    ///
    /// # Errors
    /// When the box refuses or the store does.
    pub fn ask(&self, window: &Window<'_>, device: &str) -> Result<()> {
        let device = device_name(device);
        let made = Service::Cloud.mint(window, &device)?;
        let part = |name: &str| made[name].as_str().unwrap_or_default().to_string();
        let credential = Credential::build()
            .url(self.url.clone())
            .user(part("user"))
            .secret(part("appPassword"))
            .location(String::new())
            .done();
        if credential.user().is_empty() || credential.secret().is_empty() {
            return Err(Problem::new("losos::box", tr!("tui.computer.oddAnswer")));
        }
        let kept = serde_json::json!(Kept {
            credential,
            pin: window.pin.map(str::to_string),
            device,
        });
        let label = tr!("tui.computer.cloudLabel", host = &self.url);
        self.keychain
            .store(&self.attributes(), &label, &kept.to_string())?;
        self.folder.want(true)
    }

    /// Sync while `goes_on` and the folder is wanted. Turned off and on
    /// again meanwhile, it goes on with the password made then.
    ///
    /// # Errors
    /// Without a kept password, or when another program syncs the folder.
    pub fn watch(
        &self,
        mut goes_on: impl FnMut() -> bool,
        mut seen: impl FnMut(&Status),
    ) -> Result<()> {
        loop {
            // The password is kept before the wish is, so read after it.
            let wish = self.folder.wish();
            let kept = self
                .kept()?
                .ok_or_else(|| Problem::new("losos::sync::password", tr!("tui.sync.password")))?;
            let folder = self.folder.of_person(kept.credential.user())?;
            let ways = Watch::new(
                Pass::build()
                    .folder(&folder)
                    .credential(&kept.credential)
                    .pin(kept.pin.as_deref())
                    .device(&kept.device)
                    .done(),
            );
            ways.run(|| goes_on() && self.folder.wish() == wish, &mut seen)?;
            if !goes_on() || !self.folder.wanted() {
                return Ok(());
            }
        }
    }
}

#[cfg(test)]
mod tests;
