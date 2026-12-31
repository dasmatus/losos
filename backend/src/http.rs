//! The loopback admin HTTP API.
//!
//! Bound to `127.0.0.1` only; Nginx proxies `/api/*` here for the admin UI.
//! A call is made by one of four principals ([`Principal`]):

//   * **a person**, signed in by LosOS Login (`modules/identity.nix`).
//     nginx asks it about every `/api/` request and passes the answer on as
//     `Remote-User`, over whatever the client sent; lososd looks it up in
//     `crate::people` and opens the person's sections (`crate::sections`);
//   * **the spare key**, `Authorization: Bearer <token>` with the file at
//     `$LOSOS_ADMIN_TOKEN_FILE`. It opens everything, and nginx lets it past
//     LosOS Login so the box can still be run when LosOS Login cannot;
//   * **the LosOS companion** in someone's AI tools, `Authorization: Bearer`
//     with an access token LosOS Login issued to it (`crate::companion`).
//     It reads a few routes as the person who approved it, and nothing more;
//   * **the terminal**, the same kind of token issued to `losos-tui`. It is
//     the person who approved it, so their role and sections apply as they
//     do for a session cookie.
//
// The public routes in `backend/sections.json` take neither: health, the
// first-run claim and its state read, and the terminal's two routes, whose
// envelope carries its own proof.

use crate::guard::Audit;
use crate::guard::Throttle;
use crate::io_backend::IoLosos;
pub use admin_token::AdminToken;
use guard::Guard;
use losos_admission_core::principal::Principal;
pub use serve::AdminApi;

mod access;
mod account;
mod admin_token;
mod apps;
mod asked;
mod builder;
mod chat;
mod chat_sso;
mod claim;
mod devices;
mod gate;
mod guard;
mod guesses;
mod house;
mod identity;
mod lab_order;
mod mail;
mod market;
mod market_jobs;
mod market_leave;
mod me;
mod password_rules;
mod people;
mod plugin_route;
mod profile_page;
mod repairs;
mod reply;
mod routes_box;
mod routes_chat;
mod routes_jobs;
mod routes_market;
mod routes_people;
mod routes_store;
mod routes_swarm;
mod search;
mod serve;
mod service_compose;
mod store_catalogue;
mod store_routes;
mod super_duper_secure;
mod system;
mod tag;
mod tag_assistant;
mod tag_hear;
mod tag_listen;
mod tag_mention;
mod together;
mod user_apps;
mod vm_image_copy;
mod vm_images;
mod vms;
mod windows;

/// Shared handler state.
struct Api {
    backend: IoLosos,
    token: String,
    throttle: Throttle,
    /// Wrong passwords at device setup, per address (`post_device`).
    passwords: Throttle,
    /// Tries at a secret by known callers (`guesses`).
    guesses: Throttle,
    audit: Audit,
    /// The last claim answered, so a reply lost to a proxy timeout can be
    /// given again to the same password (`crate::receipt`).
    claims: std::sync::Mutex<crate::receipt::Receipts>,
    /// The terminal client's keys and tokens (`crate::access`).
    access: crate::access::Access,
    /// This listener's own port, which a terminal call is run against.
    port: u16,
    /// The widget builder (`crate::builder`).
    builder: crate::builder::Builder,
    /// The people LosOS Login signs in (`crate::people`).
    people: crate::people::People,
    mail_domain: crate::people::MailDomain,
    /// LosOS Login's word on companion tokens (`crate::companion`).
    companion: crate::companion::Companion,
    /// LosOS Desktop computers joined to this box (`crate::directory`).
    directory: crate::directory::Directory,
    /// LosOS Login's rules and second factors (`crate::login`).
    login: crate::login::Login,
    /// LosOS Login names on LosOS Cloud's share (`crate::cloud_share`).
    share: crate::cloud_share::Share,
    /// LosOS Chat's homeserver, as far as lososd runs it (`crate::chat`).
    chat: crate::chat::Chat,
    /// Super duper secure messaging mode: per-person `SimpleX` profiles
    /// (`crate::super_duper_secure`); `None` when the mode is off.
    super_duper_secure: Option<
        std::sync::Arc<crate::super_duper_secure::Bridge<crate::super_duper_secure::WsTransport>>,
    >,
    /// The chat rooms lososd made for LosOS Repos repositories
    /// (`crate::repos_rooms`).
    repos_rooms: crate::repos_rooms::Rooms,
    /// The chat rooms lososd made for LosOS Office documents
    /// (`crate::office_rooms`).
    office_rooms: crate::office_rooms::Rooms,
    /// LosOS Cloud runs here, and with it LosOS Contacts' address books
    /// and LosOS Calendar (`LOSOS_CLOUD_CONTACTS`, `modules/cloud.nix`).
    contacts: bool,
    /// The people of the boxes paired with this one.
    mesh_people: chat::mesh_people::MeshPeople,
    /// LosOS Mail (`crate::mail`).
    mail: crate::mail::Mail,
    /// People's `OpenPGP` keys for LosOS Mail (`crate::mail_pgp`), while mail
    /// is live.
    mail_keys: Option<crate::mail_pgp::Keys>,
    /// The box's credential store (`crate::credentials`).
    credentials: crate::credentials::Credentials,
    /// Each person's picture, banner and the rest of their profile
    /// (`crate::profiles`).
    profiles: crate::profiles::Profiles,
    /// Custom roles (`crate::roles`).
    roles: crate::roles::Presets,
    /// Reports, mutes, suspensions and their log (`crate::moderation`).
    moderation: crate::moderation::Moderation,
    /// Who sees which pictures blurred, and the age marks (`crate::pictures`).
    pictures: crate::pictures::Pictures,
    /// Turns at decoding an upload (`IMAGE_JOBS`).
    image_jobs: tokio::sync::Semaphore,
    /// LosOS Tag's levels, assistants, skills and ask queue
    /// (`crate::tag`), shared in one `Arc`: the queue's runner works on
    /// the same one as the routes.
    tag: std::sync::Arc<crate::tag::Tag>,
    /// The plugins that answer every route not registered below
    /// (`crate::plugin`).
    plugins: crate::plugin::Runtime,
    /// The owner's schizo mode and the computers it reaches
    /// (`crate::schizo`).
    schizo: crate::schizo::Schizo,
    /// The disk image being copied from LosOS Cloud to the edge.
    image_copies: crate::vm_upload::cloud_copy::CloudCopies,
}

/// lososd's routes, registered in groups by what they serve.
struct Routes;

#[cfg(test)]
mod tests;
