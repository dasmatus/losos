//! What each kind of caller may reach, once it is known who they are: the
//! companion, a computer's backups and a joined computer a few routes each,
//! a person their sections, the edge its own.

use alloc::format;
use alloc::string::{String, ToString};

use losos_access_core::tokens::BackupsRoute;
use losos_people_core::directory_token::DirectoryRoute;
use losos_people_core::group::Group;
use losos_people_core::person::Person;
use losos_people_core::sections::SectionTable;
use losos_wire_core::answer::Answer;
use serde_json::Value;

use crate::person::Closed;
use crate::principal::Principal;

/// A request, placed: its method, path, route pattern and section, and what
/// an AI tool confirmed.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(build)]
pub struct Asked<'a> {
    method: &'a str,
    path: &'a str,
    pattern: &'a str,
    section: &'a str,
    confirm: Option<&'a str>,
}

/// What the rules look up in the box's files.
pub trait House {
    /// `sections.json`.
    fn sections(&self) -> &SectionTable;
    /// Why `person`'s AI tools may not make this call, by the tool that
    /// calls the route and what the person granted.
    fn agent_refusal(
        &self,
        person: &str,
        method: &str,
        pattern: &str,
        confirm: Option<&str>,
    ) -> Option<String>;
    /// The gateway that keeps this box's people and sign-in rules, if one
    /// does.
    fn gateway(&self) -> Option<String>;
    /// The mute on `person` now, as the page reads it.
    fn muted(&self, person: &str) -> Option<Value>;
}

/// Why a call is turned away: the audit's outcome, the name it is audited
/// under, and the answer.
#[derive(Debug, losos_fields::Fields)]
#[fields(get, take(answer))]
pub struct Refused {
    outcome: &'static str,
    name: String,
    answer: Answer,
}

impl Refused {
    fn new(outcome: &'static str, name: &str, answer: Answer) -> Self {
        Self {
            outcome,
            name: name.to_string(),
            answer,
        }
    }

    /// The refusal of `who` for `asked`, if any.
    #[must_use]
    pub fn of(who: &Principal, asked: &Asked<'_>, house: &impl House) -> Option<Self> {
        Self::kind(who, asked, house)
            .or_else(|| {
                who.person()
                    .and_then(|person| Self::person(person, asked, house))
            })
            .or_else(|| Self::managed(who, asked, house))
    }

    /// What the gateway decides for all its boxes is not changed here, by
    /// nobody and with no key.
    fn managed(who: &Principal, asked: &Asked<'_>, house: &impl House) -> Option<Self> {
        if !house.sections().is_managed(asked.method, asked.pattern) {
            return None;
        }
        let gateway = house.gateway()?;
        let why = format!(
            "The people and the sign-in rules of this box are kept on the edge gateway it is \
             joined to ({gateway}). Change them there, or leave the gateway on the Mesh page."
        );
        let answer = Answer::said(409, why).with("managedByEdge", true);
        Some(Self::new("refused", who.audit_name(), answer))
    }

    /// The callers held to a few routes: the companion, backups, a joined
    /// computer and the edge.
    fn kind(who: &Principal, asked: &Asked<'_>, house: &impl House) -> Option<Self> {
        let (method, path, section) = (asked.method, asked.path, asked.section);
        let error = match who {
            Principal::Companion(person) => {
                let why =
                    house.agent_refusal(person.name(), method, asked.pattern, asked.confirm)?;
                let answer = Answer::said(403, why)
                    .with("section", section)
                    .with("agents", true);
                return Some(Self::new("forbidden", person.name(), answer));
            }
            Principal::Backups(_) if !BackupsRoute::allows(method, path) => {
                "a computer's backups only fetch their own credentials"
            }
            Principal::Directory(_) if !DirectoryRoute::allows(method, path) => {
                "a joined computer only reads the people list"
            }
            Principal::Edge if !house.sections().edge_allows(method, section) => {
                "the edge gateway may manage only the apps and the settings on this box"
            }
            _ => return None,
        };
        let answer = Answer::said(403, error).with("section", section);
        Some(Self::new("forbidden", who.audit_name(), answer))
    }

    /// A person's sections, the lock LosOS Login can put on them, the
    /// guests' limits and a moderator's mute.
    fn person(person: &Person, asked: &Asked<'_>, house: &impl House) -> Option<Self> {
        let (method, pattern, section) = (asked.method, asked.pattern, asked.section);
        let (table, name) = (house.sections(), person.name().as_str());
        if let Some(closed) = Closed::to(table, person, method, section) {
            let said = Answer::said(403, closed.sentence());
            let (outcome, said) = match closed {
                Closed::Locked => ("locked", said.with("locked", true)),
                Closed::Outside => ("forbidden", said),
            };
            return Some(Self::new(outcome, name, said.with("section", section)));
        }
        if Group::Guests.is_in(person.groups()) && !table.guest_allows(method, pattern, section) {
            let answer = Answer::said(403, "guests cannot do this on this box")
                .with("guest", true)
                .with("section", section);
            return Some(Self::new("forbidden", name, answer));
        }
        if !table.is_speech(method, pattern) {
            return None;
        }
        let answer =
            Answer::said(403, "a moderator has muted you").with("muted", house.muted(name)?);
        Some(Self::new("muted", name, answer))
    }
}
