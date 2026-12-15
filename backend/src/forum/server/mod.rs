//! The HTTP side of LosOS Forum and the blogs, on the Unix socket only
//! nginx's group may open (modules/forum.nix).
//!
//! * `/forum/…` and `/blog/…`: the pages ([`losos_page::forum`]) and the
//!   forms they post. A form that changes something answers 303 back to a
//!   page, so a reload never posts twice.
//! * `/blog/<name>` and `/blog/<name>/<slug>` with an ActivityPub `Accept`,
//!   `/blog/<name>/{inbox,outbox,followers}` and `/.well-known/webfinger`:
//!   the blogs on the fediverse ([`super::activitypub`]).
//! * `/api/forum/…`: the same as JSON for the admin UI and other apps, the
//!   blogs' comment contract among it (`GET`/`POST /api/forum/comments`).
//!
//! Who is asking comes from nginx: `X-Losos-Forum-User`, `-Name` and
//! `-Groups`, empty for a visitor, whatever the client sent. A form is
//! refused when the browser says another site sent it.

use super::activitypub::{self as ap, Actor, Net};
use super::store::{self, Article, Error, Person, Post, Store, Topic};
use super::Gate;
use crate::logs::lososd::{Answer, Lososd};
use actix_web::http::{header, StatusCode};
use actix_web::{web, HttpRequest, HttpResponse};
use losos_page::forum::{
    self as page, ArticleView, CategoryView, Context, PostView, TopicView, Viewer,
};
use losos_page::html::Html;
use losos_page::i18n::{Locale, Messages};
use losos_page::nav::{self, Me};
use losos_page::shell::{self, Assets, Frame, Person as ShellPerson, Prefs};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;

/// The headers nginx sets on every request it sends here.
#[derive(Clone, Copy)]
pub enum Header {
    User,
    Name,
    Groups,
}

impl Header {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Header::User => "x-losos-forum-user",
            Header::Name => "x-losos-forum-name",
            Header::Groups => "x-losos-forum-groups",
        }
    }
}

/// The live channel's script: asks for newer messages and adds them.
#[derive(Clone, Copy)]
enum Script {
    Live,
}

impl Script {
    fn text(self) -> &'static str {
        match self {
            Script::Live => include_str!("../live.js"),
        }
    }
}

pub type GateFn = Box<dyn Fn() -> Gate + Send + Sync>;

/// Everything the service knows at start.
pub struct Forum {
    pub store: Store,
    /// The built admin UI: its stylesheet and its catalogue.
    pub ui_dir: Option<PathBuf>,
    pub gate: GateFn,
    /// The name an edge routes to this box (`losos.edgeGateway.hostname`).
    pub tunnel_name: Option<String>,
    /// The owner's own domains, a JSON list lososd keeps.
    pub public_names: Option<PathBuf>,
    pub net: Box<dyn Net>,
    pub lososd: Option<Lososd>,
    /// The sidebar has Office.
    pub office: bool,
}

fn header<'a>(req: &'a HttpRequest, name: &str) -> &'a str {
    req.headers()
        .get(name)
        .and_then(|v| v.to_str().ok())
        .map_or("", str::trim)
}

/// A sign-in name: what LosOS Login and the people file allow.
fn name_ok(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-')
        })
        && name.as_bytes()[0].is_ascii_lowercase()
}

impl Forum {
    /// The person nginx named, remembered with the name they go by.
    fn person(&self, req: &HttpRequest) -> Option<Person> {
        let name = header(req, Header::User.name());
        if !name_ok(name) {
            return None;
        }
        let display = header(req, Header::Name.name());
        let _ = self.store.saw(name, display);
        Some(Person {
            name: name.to_string(),
            admin: header(req, Header::Groups.name())
                .split(',')
                .any(|g| g.trim() == crate::people::ADMINS),
        })
    }

    fn gate(&self) -> Gate {
        (self.gate)()
    }

    /// The box's public name, which the fediverse knows it by: the owner's
    /// first own domain, else the name its edge routes to it.
    #[must_use]
    pub fn public_host(&self) -> Option<String> {
        let own = self
            .public_names
            .as_ref()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| serde_json::from_slice::<Vec<String>>(&b).ok())
            .and_then(|names| names.into_iter().next());
        own.or_else(|| self.tunnel_name.clone()).filter(|h| {
            !h.is_empty()
                && h.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b':'))
        })
    }

    /// Whether posts go out to the fediverse now.
    fn federating(&self) -> Option<String> {
        self.gate()
            .open
            .then(|| self.public_host())
            .flatten()
            .map(|h| format!("https://{h}"))
    }

    fn ui_file(&self, name: &str) -> Option<Vec<u8>> {
        std::fs::read(self.ui_dir.as_ref()?.join(name)).ok()
    }

    fn messages(&self, locale: Locale) -> Messages {
        for l in [locale, Locale::En] {
            if let Some(bytes) = self.ui_file(&format!("basic/messages.{}.json", l.code())) {
                return Messages::parse(l, &bytes);
            }
        }
        Messages::from_pairs(locale, &[])
    }

    fn assets(&self) -> Assets {
        self.ui_file("index.html")
            .map(|b| Assets::from_index(&String::from_utf8_lossy(&b)))
            .unwrap_or_default()
    }
}

mod api;
mod articles;
mod blogs;
mod board;
mod comments;
mod deliver;
mod forms;
mod frame;
mod inbox;
mod routes;
mod save;
mod views;
mod write;
use api::*;
use articles::*;
use blogs::*;
use board::*;
use comments::*;
pub use deliver::*;
pub use forms::*;
use frame::*;
pub use inbox::*;
pub use routes::*;
use save::*;
use views::*;
use write::*;

#[cfg(test)]
mod tests;
