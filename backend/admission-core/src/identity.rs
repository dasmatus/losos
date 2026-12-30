//! Who a request comes from: a person, a program or the spare key.

use alloc::string::String;

use losos_chat_core::companion::{Client, Introspection};
use losos_people_core::directory::Computer;
use losos_people_core::directory_token::DirectoryToken;
use losos_people_core::person::Person;

use crate::principal::Principal;
use crate::secret::Secret;

/// A request as far as it says who sent it.
pub trait Presented {
    /// A header's text, trimmed; `None` when it is empty.
    fn header(&self, name: &str) -> Option<&str>;
    /// Whether the connection came from the box itself.
    fn is_loopback(&self) -> bool;
}

/// What the box knows and only lososd can look up.
pub trait Known {
    /// Whether this is the box's admin token.
    fn is_admin_token(&self, presented: &str) -> bool;
    /// Whether this is the token the box and its edge share, and the owner
    /// lets that edge manage the box now.
    fn is_managing_edge(&self, presented: Option<&str>) -> bool;
    /// Whether nginx has LosOS Login sign people in on this box.
    fn signs_in(&self) -> bool;
    /// The person of this name, when the people file lists them.
    fn person(&self, name: &str) -> Option<Person>;
    /// The joined computer this token was made for.
    fn computer(&self, token: &str) -> Option<Computer>;
    /// Whose token of LosOS Login's this is, asked at `host`.
    fn login(&self, token: &str, host: &str) -> Option<(String, Client)>;
    /// `person` as their AI tools act, by what they granted them.
    fn as_agent(&self, person: Person) -> Person;
}

/// Who a request comes from.
#[derive(Debug, Clone, Copy)]
pub struct Identity;

impl Identity {
    /// Who made the request, if anyone this box knows.
    // The admin token is the spare key, unless it comes with `X-Losos-As`:
    // that is lososd replaying a terminal call for the person whose token it
    // was, and only a holder of the admin token can say it. Without the
    // token, `Remote-User` names the person nginx had LosOS Login sign in.
    // That header is trusted because only root and nginx can connect to the
    // port (the owner rule in `modules/daemon.nix`) and nginx sets it on
    // every location that proxies here, empty when nobody signed in.
    pub fn of(request: &impl Presented, box_: &impl Known) -> Option<Principal> {
        // nginx's `losos-manage.invalid` server, which takes only loopback,
        // where the box's tunnel to its edge lands (modules/proxy.nix), sets
        // this on every request and every other location clears it. Such a
        // request is the edge or nobody: no spare key, no person.
        if request.header("x-losos-via-edge").is_some() {
            return (request.is_loopback()
                && box_.is_managing_edge(request.header("x-losos-edge")))
            .then_some(Principal::Edge);
        }
        let bearer = request.header("authorization").and_then(Secret::bearer);
        if bearer.is_some_and(|token| box_.is_admin_token(token)) {
            return match request.header("x-losos-as") {
                Some(name) => box_.person(name).map(Principal::Person),
                None => Some(Principal::Spare),
            };
        }
        if let Some(token) = bearer {
            return Self::of_token(token, request, box_);
        }
        let name = request.header("remote-user")?;
        if !request.is_loopback() || !box_.signs_in() {
            return None;
        }
        box_.person(name).map(Principal::Person)
    }

    /// Whose Bearer token this is, when it is not the admin token.
    fn of_token(token: &str, request: &impl Presented, box_: &impl Known) -> Option<Principal> {
        // A joined computer's own token, which only this box made and only
        // lososd checks.
        if DirectoryToken::is_one(token) {
            return box_.computer(token).map(Principal::Directory);
        }
        // nginx passes a Bearer header on without asking LosOS Login; a token
        // of LosOS Login's is checked with LosOS Login, at the address the
        // request came to, which is where it was issued.
        if !(request.is_loopback() && box_.signs_in() && Introspection::is_login_token(token)) {
            return None;
        }
        let host = request
            .header("x-forwarded-host")
            .or_else(|| request.header("host"))?;
        let (name, client) = box_.login(token, host)?;
        let person = box_.person(&name)?;
        Some(match client {
            Client::Companion => Principal::Companion(box_.as_agent(person)),
            Client::Backups => Principal::Backups(person),
            // The terminal's token is the person, so their role and sections
            // apply as they do for a session cookie.
            Client::Tui => Principal::Person(person),
        })
    }
}
