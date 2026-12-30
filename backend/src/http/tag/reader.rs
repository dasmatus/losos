//! Who reads through LosOS Tag, and at which clearance.

use crate::http::guard::Guard;
use crate::http::Api;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_admission_core::principal::Principal;

/// Who reads through LosOS Tag, and at which clearance.
pub(in crate::http) struct TagReader;

impl TagReader {
    /// Who a tag call is: the person's own name and admin bit (the companion
    /// in their AI tools is them), "admin" for the spare key, and anyone else
    /// by their own name with no admin rights.
    pub(in crate::http) fn tag_who(who: &Principal) -> (String, bool) {
        match who {
            Principal::Person(p) | Principal::Companion(p) => (p.name().clone(), p.is_admin()),
            Principal::Spare => ("admin".into(), true),
            other => (other.audit_name().to_string(), false),
        }
    }

    /// What a tag call may read ([`crate::tag::Reader`]): the spare key the
    /// owner's, a person their own, anyone else nothing.
    pub(in crate::http) fn tag_reader(api: &Api, who: &Principal) -> crate::tag::Reader {
        match who {
            Principal::Spare => crate::tag::Reader::spare(),
            Principal::Person(p) | Principal::Companion(p) => Self::tag_reader_of(api, p),
            other => crate::tag::Reader::default().with_name(other.audit_name().to_string()),
        }
    }

    /// What a person may read: their own repositories (any, as an
    /// administrator), the owner's files only as the owner, and the rooms the
    /// homeserver says they joined (none when it does not answer).
    pub(in crate::http) fn tag_reader_of(
        api: &Api,
        person: &crate::people::Person,
    ) -> crate::tag::Reader {
        crate::tag::Reader::build()
            .name(person.name().clone())
            .admin(person.is_admin())
            .owner(person.groups().iter().any(|g| g == crate::people::OWNER))
            .rooms(api.chat.joined_rooms(person.name()).unwrap_or_default())
            .done()
    }

    /// `GET /api/tag`: the whole screen: the levels, areas, assistants and
    /// skills the caller may see, their asks and their past conversations.
    pub(in crate::http) async fn get_tag(api: web::Data<Api>, req: HttpRequest) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/tag", false, |who| {
            let (person, admin) = Self::tag_who(who);
            HttpResponse::Ok().json(api.tag.view(&person, admin))
        })
        .await
    }
}
