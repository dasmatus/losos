//! The SFU's HTTP side, on a socket only nginx can open. nginx serves
//! `/calls/api/` behind LosOS Login and names the person it signed in as
//! `Remote-User` ([`super::person`]); it serves a guest's `/calls/guest/ws`
//! to the internet, where the invite is the way in.

use super::person::Resolve;
use super::sfu::Command;
use super::wire::ClientMsg;
use actix_web::{web, HttpRequest};
use losos_calls_core::ids::CallId;
use signal::Signal;
use std::sync::Arc;
use tokio::sync::mpsc;

pub mod graph;
mod invite;
mod rings;
mod signal;
mod socket;
mod start;

#[derive(Clone, losos_fields::Fields)]
#[fields(get(commands, resolve, ffmpeg), build)]
pub struct State {
    commands: mpsc::Sender<Command>,
    resolve: Arc<dyn Resolve>,
    /// Who is in a room, asked of the homeserver with the person's token.
    rooms: Arc<dyn super::rooms::Rooms>,
    /// The ffmpeg podcast mode streams through; none turns streaming off.
    ffmpeg: Option<std::path::PathBuf>,
    /// The edge that makes guest links; none, and there are no guests.
    edge: Option<Arc<super::guests::Edge>>,
    /// The GraphQL API's schema ([`graph::Caller::schema`]).
    graph: losos_graph::Schema,
}

impl State {
    /// The routes, for an `App`: starting, declining and inviting ([`graph`]),
    /// a page's signalling, podcast mode ([`super::stream`]) and the calls
    /// that ring a person.
    pub fn routes(cfg: &mut web::ServiceConfig) {
        let member =
            |state, req: HttpRequest, body| async move { Signal::member(state, &req, body) };
        let guest = |state, req: HttpRequest, body| async move { Signal::guest(state, &req, body) };
        cfg.service(
            web::scope("/calls/api")
                .app_data(web::PayloadConfig::new(ClientMsg::max_len()))
                .route("/graphql", web::get().to(graph::Caller::serve))
                .route("/graphql", web::post().to(graph::Caller::serve))
                .route("/ws", web::get().to(member))
                .route("/stream", web::get().to(super::stream::ws))
                .route("/rings", web::get().to(rings::RingPages::open)),
        );
        cfg.service(web::scope("/calls/guest").route("/ws", web::get().to(guest)));
    }
}

/// A new name nobody can guess.
struct Minted;

impl Minted {
    /// For a call or an invite; `None` when the system has no randomness.
    fn hex() -> Option<String> {
        use ring::rand::SecureRandom;
        let mut bits = [0u8; 16];
        ring::rand::SystemRandom::new().fill(&mut bits).ok()?;
        Some(CallId::hex(bits))
    }
}
