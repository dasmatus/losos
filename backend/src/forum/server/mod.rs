//! The HTTP side on the Unix socket only nginx's group may open: the pages
//! under `/forum/` and `/blog/` (a changing form answers 303), `ActivityPub`
//! and `WebFinger` for the blogs, and GraphQL at `/api/forum/graphql`, the
//! comment contract among it. Who asks comes from nginx's `X-Losos-Forum-*`
//! headers; a form another site sent is refused.

use super::activitypub::Net;
use super::store::{self, Article, Error, Person, Post, Store, Topic};
use super::Gate;
use crate::logs::lososd::{Answer, Lososd};
use actix_web::http::{header, StatusCode};
use actix_web::{web, HttpRequest, HttpResponse};
use losos_forum_core::activitypub::{self as ap, Actor};
use losos_forum_core::forms::{ArticleForm, BodyForm, CategoryForm, ModerateForm, TopicForm};
use losos_forum_core::request::{Header, Query, SignInName};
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

pub type GateFn = Box<dyn Fn() -> Gate + Send + Sync>;

/// Everything the service knows at start.
#[derive(losos_fields::Fields)]
#[fields(build)]
pub struct Forum {
    store: Store,
    /// The built admin UI: its stylesheet and its catalogue.
    ui_dir: Option<PathBuf>,
    gate: GateFn,
    /// The name an edge routes to this box (`losos.edgeGateway.hostname`).
    tunnel_name: Option<String>,
    /// The owner's own domains, a JSON list lososd keeps.
    public_names: Option<PathBuf>,
    net: Box<dyn Net>,
    lososd: Option<Lososd>,
    /// The sidebar has Office.
    office: bool,
    /// [`Graph::schema`].
    graph: losos_graph::Schema,
}

impl Forum {
    /// The person nginx named, remembered with the name they go by.
    fn person(&self, req: &HttpRequest) -> Option<Person> {
        let name = Requests::header(req, Header::User.name());
        if !SignInName::is_ok(name) {
            return None;
        }
        let display = Requests::header(req, Header::Name.name());
        let _ = self.store.saw(name, display);
        Some(
            Person::build()
                .name(name.to_string())
                .admin(
                    Requests::header(req, Header::Groups.name())
                        .split(',')
                        .any(|g| g.trim() == crate::people::ADMINS),
                )
                .done(),
        )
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
            .open()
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
            .map_or_default(|b| Assets::from_index(&String::from_utf8_lossy(&b)))
    }
}

mod api;
mod articles;
mod blogs;
mod board;
mod comments;
mod ctx;
mod deliver;
mod forms;
mod frame;
mod given;
mod graph;
mod inbox;
mod person;
mod publish;
mod refusal;
mod request;
mod routes;
mod save;
mod views;
mod write;
use api::{Api, Route};
use articles::Articles;
use blogs::Blogs;
use board::Board;
use comments::Comments;
use ctx::Ctx;
pub use deliver::*;
use forms::Forms;
use frame::Frames;
use given::Given;
pub use graph::Graph;
use inbox::Inbox;
use person::PersonActivity;
use publish::Publishing;
use refusal::{Caller, Refusal, Reply};
pub use request::*;
pub use routes::*;
use save::Saving;
use views::Views;
use write::Writing;

#[cfg(test)]
mod tests;
