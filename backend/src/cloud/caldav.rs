//! `CalDAV` and `CardDAV`, at the addresses the sync apps expect, so a phone
//! that synced calendars and contacts (`DAVx5`, iOS, the sync apps' account
//! setup, Thunderbird) finds them in the same place. No scheduling and no
//! sharing yet: a person sees their own collections. The data is in
//! [`crate::cloud::pim`], the rules in `losos_cloud_core::caldav`.

use crate::cloud::auth::Who;
use crate::cloud::dav::{dav_error, depth, read_body, store_error};
use crate::cloud::pim::{self, Collection, CollectionFields, Expect, Object, PutError};
use crate::cloud::store::StoreError;
use crate::cloud::util::http_date;
use crate::cloud::xml::{self, Element, PropRequest, Response};
use crate::cloud::Cloud;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_cloud_core::caldav::{
    BodyLimit, Condition, Fields, Kind, Member, Patch, Person, Report, Rights, Shelf, Since, Window,
};

pub use losos_cloud_core::caldav::Place;

/// `None`: not a calendar or contacts path; the files' `WebDAV` takes it.
pub(crate) fn route(raw: &str) -> Option<Result<Place, ()>> {
    Place::route(raw)
}

pub(crate) fn principal_href(login: &str) -> String {
    Person::address(login)
}

impl From<pim::Kind> for Kind {
    fn from(kind: pim::Kind) -> Kind {
        match kind {
            pim::Kind::Calendar => Kind::Calendar,
            pim::Kind::AddressBook => Kind::AddressBook,
        }
    }
}

impl From<Kind> for pim::Kind {
    fn from(kind: Kind) -> pim::Kind {
        match kind {
            Kind::Calendar => pim::Kind::Calendar,
            Kind::AddressBook => pim::Kind::AddressBook,
        }
    }
}

impl<'a> From<&'a Who> for Person<'a> {
    fn from(who: &'a Who) -> Person<'a> {
        Person::build()
            .login(who.login())
            .name(who.name())
            .email(who.email())
            .done()
    }
}

impl<'a> From<&'a Collection> for Shelf<'a> {
    fn from(row: &'a Collection) -> Shelf<'a> {
        Shelf::build()
            .kind(row.kind().into())
            .owner(row.owner())
            .uri(row.uri())
            .name(row.name())
            .description(row.description())
            .color(row.color().as_deref())
            .components(row.components())
            .timezone(row.timezone().as_deref())
            .position(row.position())
            .sync(row.sync())
            .done()
    }
}

impl<'a> From<&'a Object> for Member<'a> {
    fn from(row: &'a Object) -> Member<'a> {
        Member::build()
            .uri(row.uri())
            .data(row.data())
            .etag(row.etag())
            .component(row.component().as_deref())
            .modified(row.modified())
            .done()
    }
}

impl From<Fields> for CollectionFields {
    fn from(fields: Fields) -> CollectionFields {
        CollectionFields::build()
            .name(fields.name().clone())
            .description(fields.description().clone())
            .color(fields.color().clone())
            .components(fields.components().clone())
            .timezone(fields.timezone().clone())
            .position(fields.position())
            .done()
    }
}

fn collection_response(cloud: &Cloud, who: &Who, c: &Collection, req: &PropRequest) -> Response {
    let read_only = crate::cloud::calendar::read_only(&cloud.store, c.id());
    Shelf::from(c)
        .properties(who.login(), Rights::of(read_only))
        .answer(req)
}

fn object_response(c: &Collection, o: &Object, req: &PropRequest) -> Response {
    Member::from(o).response(&Shelf::from(c), req)
}

fn multistatus(responses: &[Response], token: Option<&str>) -> HttpResponse {
    HttpResponse::build(StatusCode::MULTI_STATUS)
        .content_type("application/xml; charset=utf-8")
        .body(Report::document(responses, token))
}

/// A DAV precondition failure.
fn condition(status: StatusCode, failed: &Condition) -> HttpResponse {
    HttpResponse::build(status)
        .content_type("application/xml; charset=utf-8")
        .body(failed.document())
}

fn not_found() -> HttpResponse {
    dav_error(
        StatusCode::NOT_FOUND,
        "Sabre\\DAV\\Exception\\NotFound",
        "no such calendar, address book or object",
    )
}

fn forbidden(message: &str) -> HttpResponse {
    dav_error(
        StatusCode::FORBIDDEN,
        "Sabre\\DAV\\Exception\\Forbidden",
        message,
    )
}

fn method_not_allowed() -> HttpResponse {
    dav_error(
        StatusCode::METHOD_NOT_ALLOWED,
        "Sabre\\DAV\\Exception\\MethodNotAllowed",
        "not here",
    )
}

/// An `ETag` precondition as stored: quoted, never weak.
fn etag_header(req: &HttpRequest, name: &str) -> Option<String> {
    let v = req.headers().get(name)?.to_str().ok()?.trim();
    let v = v.strip_prefix("W/").unwrap_or(v);
    Some(v.to_owned())
}

struct Body;

impl Body {
    async fn xml_body(body: web::Payload) -> Result<Option<Element>, Box<HttpResponse>> {
        let bytes = read_body(body, BodyLimit::Xml.bytes()).await?;
        let text = String::from_utf8_lossy(&bytes);
        if text.trim().is_empty() {
            return Ok(None);
        }
        xml::parse(&text).map(Some).map_err(|e| {
            Box::new(dav_error(
                StatusCode::BAD_REQUEST,
                "Sabre\\DAV\\Exception\\BadRequest",
                &e.to_string(),
            ))
        })
    }
}

/// Handle a calendar or contacts request, or `None` to leave it to the
/// files' `WebDAV`.
pub async fn handle(
    cloud: &Cloud,
    who: &Who,
    req: &HttpRequest,
    body: web::Payload,
) -> Option<HttpResponse> {
    let Ok(place) = Place::route(req.path())? else {
        return Some(not_found());
    };
    let owner = place.owner().unwrap_or(who.login());
    if owner != *who.login() {
        return Some(forbidden("not your calendars or contacts"));
    }
    if let Err(e) = pim::ensure_defaults(&cloud.store, owner) {
        return Some(store_error(&e));
    }
    let method = req.method().as_str().to_owned();
    Some(match (&place, method.as_str()) {
        (_, "PROPFIND") => propfind(cloud, who, req, &place, body).await,
        (Place::Collection(..), "REPORT") => report(cloud, &place, body).await,
        (_, "REPORT") => {
            // principal-property-search and the like: nobody to find.
            let _ = read_body(body, BodyLimit::Xml.bytes()).await;
            multistatus(&[], None)
        }
        (Place::Collection(..), "PROPPATCH") => proppatch(cloud, &place, body).await,
        (Place::Collection(..), "MKCALENDAR" | "MKCOL") => mkcol(cloud, &place, body).await,
        (Place::Collection(..), "DELETE") => match collection_of(cloud, &place) {
            Ok(c) => match pim::delete_collection(&cloud.store, &c) {
                Ok(()) => HttpResponse::NoContent().finish(),
                Err(e) => store_error(&e),
            },
            Err(r) => *r,
        },
        (Place::Object(..), "GET" | "HEAD") => get(cloud, &place, method == "HEAD"),
        (Place::Object(..), "PUT") => put(cloud, &place, req, body).await,
        (Place::Object(..), "DELETE") => delete(cloud, &place, req),
        _ => method_not_allowed(),
    })
}

fn collection_of(cloud: &Cloud, place: &Place) -> Result<Collection, Box<HttpResponse>> {
    let Some((kind, owner, uri)) = place.collection() else {
        return Err(Box::new(not_found()));
    };
    pim::collection(&cloud.store, owner, kind.into(), uri).map_err(|e| {
        Box::new(match e {
            StoreError::NotFound => not_found(),
            e => store_error(&e),
        })
    })
}

impl Body {
    /// A PROPFIND's body: which properties the client asks for.
    async fn propfind_body(body: web::Payload) -> Result<PropRequest, Box<HttpResponse>> {
        let bytes = read_body(body, BodyLimit::Xml.bytes()).await?;
        xml::parse_propfind(&String::from_utf8_lossy(&bytes)).map_err(|e| {
            Box::new(dav_error(
                StatusCode::BAD_REQUEST,
                "Sabre\\DAV\\Exception\\BadRequest",
                &e.to_string(),
            ))
        })
    }
}

async fn propfind(
    cloud: &Cloud,
    who: &Who,
    req: &HttpRequest,
    place: &Place,
    body: web::Payload,
) -> HttpResponse {
    let preq = match Body::propfind_body(body).await {
        Ok(p) => p,
        Err(r) => return *r,
    };
    let deep = depth(req) != Some(0);
    let person = Person::from(who);
    let mut out = Vec::new();
    match place {
        Place::Top(what) => out = person.top(what, &preq, deep),
        Place::Principal(_) => out.push(person.principal().answer(&preq)),
        Place::Home(kind, owner) => {
            out.push(person.folder(kind.home(owner), owner).answer(&preq));
            if deep {
                match pim::collections(&cloud.store, owner, (*kind).into()) {
                    Ok(list) => out.extend(
                        list.iter()
                            .map(|c| collection_response(cloud, who, c, &preq)),
                    ),
                    Err(e) => return store_error(&e),
                }
            }
        }
        Place::Collection(..) => {
            let c = match collection_of(cloud, place) {
                Ok(c) => c,
                Err(r) => return *r,
            };
            out.push(collection_response(cloud, who, &c, &preq));
            if deep {
                match pim::objects(&cloud.store, &c) {
                    Ok(list) => out.extend(list.iter().map(|o| object_response(&c, o, &preq))),
                    Err(e) => return store_error(&e),
                }
            }
        }
        Place::Object(_, _, _, uri) => {
            let c = match collection_of(cloud, place) {
                Ok(c) => c,
                Err(r) => return *r,
            };
            match pim::object(&cloud.store, &c, uri) {
                Ok(o) => out.push(object_response(&c, &o, &preq)),
                Err(StoreError::NotFound) => return not_found(),
                Err(e) => return store_error(&e),
            }
        }
    }
    multistatus(&out, None)
}

async fn report(cloud: &Cloud, place: &Place, body: web::Payload) -> HttpResponse {
    let c = match collection_of(cloud, place) {
        Ok(c) => c,
        Err(r) => return *r,
    };
    let root = match Body::xml_body(body).await {
        Ok(Some(r)) => r,
        Ok(None) => {
            return dav_error(
                StatusCode::BAD_REQUEST,
                "Sabre\\DAV\\Exception\\BadRequest",
                "an empty report",
            )
        }
        Err(r) => return *r,
    };
    let preq = Report::properties(&root);
    match Report::of(&root) {
        Some(Report::Multiget) => {
            let named = Shelf::from(&c).named_in(&root);
            let out: Vec<Response> = named
                .into_iter()
                .map(|(raw, uri)| {
                    uri.and_then(|u| pim::object(&cloud.store, &c, &u).ok())
                        .map_or_else(|| Response::gone(raw), |o| object_response(&c, &o, &preq))
                })
                .collect();
            multistatus(&out, None)
        }
        Some(Report::CalendarQuery) => {
            let window = Window::read(&root, |v| pim::parse_time(v).map(|t| t.0));
            query(cloud, &c, &window, &preq)
        }
        Some(Report::AddressBookQuery) => query(cloud, &c, &Window::default(), &preq),
        Some(Report::Sync) => sync(cloud, &c, &root, &preq),
        None => dav_error(
            StatusCode::FORBIDDEN,
            "Sabre\\DAV\\Exception\\ReportNotSupported",
            "this report is not supported here",
        ),
    }
}

/// The objects a query's window takes.
fn query(cloud: &Cloud, c: &Collection, window: &Window, preq: &PropRequest) -> HttpResponse {
    let list = match pim::objects(&cloud.store, c) {
        Ok(l) => l,
        Err(e) => return store_error(&e),
    };
    let out: Vec<Response> = list
        .iter()
        .filter(|o| window.takes(o.component().as_deref(), o.first(), o.last()))
        .map(|o| object_response(c, o, preq))
        .collect();
    multistatus(&out, None)
}

/// What changed since the sync token the client sent.
fn sync(cloud: &Cloud, c: &Collection, root: &Element, preq: &PropRequest) -> HttpResponse {
    let shelf = Shelf::from(c);
    let mut out = Vec::new();
    let changes = match Since::read(root) {
        Since::Start => match pim::objects(&cloud.store, c) {
            Ok(list) => {
                out.extend(list.iter().map(|o| object_response(c, o, preq)));
                pim::Changes::default()
            }
            Err(e) => return store_error(&e),
        },
        Since::Change(number) => match pim::Changed::changes_since(&cloud.store, c, number) {
            Ok(Some(changes)) => changes,
            Ok(None) => return condition(StatusCode::FORBIDDEN, &Condition::ValidSyncToken),
            Err(e) => return store_error(&e),
        },
        Since::Unknown => return condition(StatusCode::FORBIDDEN, &Condition::ValidSyncToken),
    };
    for uri in changes.changed() {
        if let Ok(o) = pim::object(&cloud.store, c, uri) {
            out.push(object_response(c, &o, preq));
        }
    }
    for uri in changes.deleted() {
        out.push(Response::gone(shelf.object_href(uri)));
    }
    multistatus(&out, Some(&shelf.sync_token()))
}

async fn mkcol(cloud: &Cloud, place: &Place, body: web::Payload) -> HttpResponse {
    let Place::Collection(kind, owner, uri) = place else {
        return method_not_allowed();
    };
    let root = match Body::xml_body(body).await {
        Ok(r) => r,
        Err(r) => return *r,
    };
    let fields = match Fields::of_new(*kind, root.as_ref()) {
        Ok(f) => f.into(),
        Err(why) => return forbidden(why),
    };
    match pim::create(&cloud.store, owner, (*kind).into(), uri, &fields) {
        Ok(_) => HttpResponse::Created().finish(),
        Err(StoreError::Exists) => method_not_allowed(),
        Err(e) => store_error(&e),
    }
}

async fn proppatch(cloud: &Cloud, place: &Place, body: web::Payload) -> HttpResponse {
    let c = match collection_of(cloud, place) {
        Ok(c) => c,
        Err(r) => return *r,
    };
    let bytes = match read_body(body, BodyLimit::Xml.bytes()).await {
        Ok(b) => b,
        Err(r) => return *r,
    };
    let mut patch = match xml::parse_proppatch(&String::from_utf8_lossy(&bytes)) {
        Ok(changes) => Patch::new(changes),
        Err(e) => {
            return dav_error(
                StatusCode::BAD_REQUEST,
                "Sabre\\DAV\\Exception\\BadRequest",
                &e.to_string(),
            )
        }
    };
    let href = Shelf::from(&c).href();
    if let Some(refusal) = patch.refusal(href.clone()) {
        return multistatus(&[refusal], None);
    }
    let fields = std::mem::take(patch.fields_mut()).into();
    if let Err(e) = pim::update(&cloud.store, &c, &fields) {
        return store_error(&e);
    }
    multistatus(&[patch.done(href)], None)
}

fn get(cloud: &Cloud, place: &Place, head: bool) -> HttpResponse {
    let Place::Object(kind, _, _, uri) = place else {
        return method_not_allowed();
    };
    let c = match collection_of(cloud, place) {
        Ok(c) => c,
        Err(r) => return *r,
    };
    match pim::object(&cloud.store, &c, uri) {
        Ok(o) => {
            let mut b = HttpResponse::Ok();
            b.content_type(Member::from(&o).content_type(*kind))
                .insert_header(("ETag", o.etag().clone()))
                .insert_header(("Last-Modified", http_date(o.modified())));
            if head {
                b.insert_header(("Content-Length", o.data().len().to_string()))
                    .finish()
            } else {
                b.body(o.data().clone())
            }
        }
        Err(StoreError::NotFound) => not_found(),
        Err(e) => store_error(&e),
    }
}

async fn put(cloud: &Cloud, place: &Place, req: &HttpRequest, body: web::Payload) -> HttpResponse {
    let Place::Object(kind, _, _, uri) = place else {
        return method_not_allowed();
    };
    let c = match collection_of(cloud, place) {
        Ok(c) => c,
        Err(r) => return *r,
    };
    if crate::cloud::calendar::read_only(&cloud.store, c.id()) {
        return subscribed();
    }
    let bytes = match read_body(body, BodyLimit::Object.bytes()).await {
        Ok(b) => b,
        Err(r) => return *r,
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return invalid(*kind);
    };
    let if_match = etag_header(req, "if-match");
    let expect = if etag_header(req, "if-none-match").as_deref() == Some("*") {
        Expect::New
    } else if let Some(e) = &if_match {
        Expect::Etag(e)
    } else {
        Expect::Any
    };
    match pim::put(&cloud.store, &c, uri, &text, expect) {
        Ok((etag, created)) => {
            let mut b = if created {
                HttpResponse::Created()
            } else {
                HttpResponse::NoContent()
            };
            b.insert_header(("ETag", etag)).finish()
        }
        Err(PutError::Invalid) => invalid(*kind),
        Err(PutError::Unsupported) => {
            condition(StatusCode::FORBIDDEN, &Condition::SupportedComponent)
        }
        Err(PutError::UidConflict(other)) => {
            let address = Shelf::from(&c).object_href(&other);
            let conflict = Condition::NoUidConflict(*kind, address);
            condition(StatusCode::CONFLICT, &conflict)
        }
        Err(PutError::Store(e)) => store_error(&e),
    }
}

/// A write into a subscribed calendar, whose events only its feed changes.
fn subscribed() -> HttpResponse {
    condition(StatusCode::FORBIDDEN, &Condition::NeedPrivileges)
}

fn invalid(kind: Kind) -> HttpResponse {
    condition(StatusCode::FORBIDDEN, &Condition::ValidData(kind))
}

fn delete(cloud: &Cloud, place: &Place, req: &HttpRequest) -> HttpResponse {
    let Place::Object(_, _, _, uri) = place else {
        return method_not_allowed();
    };
    let c = match collection_of(cloud, place) {
        Ok(c) => c,
        Err(r) => return *r,
    };
    if crate::cloud::calendar::read_only(&cloud.store, c.id()) {
        return subscribed();
    }
    let if_match = etag_header(req, "if-match");
    match pim::delete_object(&cloud.store, &c, uri, if_match.as_deref()) {
        Ok(()) => HttpResponse::NoContent().finish(),
        Err(StoreError::NotFound) => not_found(),
        Err(e) => store_error(&e),
    }
}
