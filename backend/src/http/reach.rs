//! What each kind of caller may reach, once it is known who they are: the
//! companion, a computer's backups and a joined computer a few routes
//! each, a person their sections, the edge its own.

use super::{Api, Principal};
use actix_web::{HttpRequest, HttpResponse};
use serde_json::{json, Value};

/// A request, placed: its method, route pattern and section.
#[derive(losos_fields::Fields)]
#[fields(build)]
pub(super) struct Asked<'a> {
    api: &'a Api,
    req: &'a HttpRequest,
    method: &'a str,
    pattern: &'a str,
    section: &'a str,
}

/// Why a call is turned away: the audit's outcome, the name it is audited
/// under, and the answer.
#[derive(losos_fields::Fields)]
#[fields(get, take(answer))]
pub(super) struct Refused {
    outcome: &'static str,
    name: String,
    answer: HttpResponse,
}

impl Refused {
    fn forbidden(outcome: &'static str, name: &str, body: &Value) -> Refused {
        Refused {
            outcome,
            name: name.to_string(),
            answer: HttpResponse::Forbidden().json(body),
        }
    }
}

impl Principal {
    /// The refusal of this caller for `asked`, if any.
    pub(super) fn refusal(&self, asked: &Asked<'_>) -> Option<Refused> {
        self.kind_refusal(asked)
            .or_else(|| self.person_refusal(asked))
    }

    /// The callers held to a few routes: the companion, backups, a joined
    /// computer and the edge.
    fn kind_refusal(&self, asked: &Asked<'_>) -> Option<Refused> {
        let (method, path, section) = (asked.method, asked.req.path(), asked.section);
        let (name, error) = match self {
            Principal::Companion(person) => {
                let catalogue = crate::agents::Catalogue::bare();
                let confirm = asked.req.headers().get("x-losos-confirm");
                let refusal = crate::agents::GrantFile::from_env()
                    .of(person.name())
                    .check(
                        catalogue.for_route(method, asked.pattern),
                        confirm.and_then(|value| value.to_str().ok()),
                    )
                    .err()?;
                let body =
                    json!({ "error": refusal.sentence(), "section": section, "agents": true });
                return Some(Refused::forbidden("forbidden", person.name(), &body));
            }
            Principal::Backups(person) if !losos_access::backups_route(method, path) => (
                person.name().as_str(),
                "a computer's backups only fetch their own credentials",
            ),
            Principal::Directory(computer) if !crate::directory::route_allowed(method, path) => (
                computer.device().as_str(),
                "a joined computer only reads the people list",
            ),
            Principal::Edge if !crate::sections::edge_allows(method, section) => (
                "edge",
                "the edge may manage only LosOS Cloud, LosOS Repos, AI and the apps on this box",
            ),
            _ => return None,
        };
        let body = json!({ "error": error, "section": section });
        Some(Refused::forbidden("forbidden", name, &body))
    }

    /// A person's sections, the lock LosOS Login can put on them, the
    /// guests' limits and a moderator's mute.
    fn person_refusal(&self, asked: &Asked<'_>) -> Option<Refused> {
        let (method, pattern, section) = (asked.method, asked.pattern, asked.section);
        let person = self.person()?;
        let name = person.name().as_str();
        let locked = person
            .groups()
            .iter()
            .any(|group| group == crate::people::LOCKED);
        // A rule of LosOS Login holds them to their own account until they
        // comply (`crate::login`): that, and what every signed-in page
        // reads, is all they reach.
        if locked && !matches!(section, "account" | "signed-in" | "public") {
            let body = json!({
                "error": "finish what LosOS Login asks of your account first",
                "locked": true,
                "section": section,
            });
            return Some(Refused::forbidden("locked", name, &body));
        }
        let locked_to_account = section == "account" && locked;
        if !locked_to_account && !crate::sections::allows(person, method, section) {
            let body = json!({
                "error": "your account cannot use this part of the box",
                "section": section,
            });
            return Some(Refused::forbidden("forbidden", name, &body));
        }
        if person
            .groups()
            .iter()
            .any(|group| group == crate::roles::GUESTS)
            && !crate::sections::guest_allows(method, pattern, section)
        {
            let body = json!({
                "error": "guests cannot do this on this box",
                "guest": true,
                "section": section,
            });
            return Some(Refused::forbidden("forbidden", name, &body));
        }
        if !crate::sections::speech(method, pattern) {
            return None;
        }
        let hold = asked.api.moderation.muted(name, crate::login::now())?;
        let body = json!({ "error": "a moderator has muted you", "muted": hold });
        Some(Refused::forbidden("muted", name, &body))
    }
}
