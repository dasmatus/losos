use super::{ap, store, web, Actor, Blogs, Error, Forms, Forum, HttpRequest};
use super::{HttpResponse, Query, Requests, Value};
use losos_forum_core::activitypub::{Incoming, Reply};
use losos_forum_core::reference::Reference;

/// `ActivityPub`'s outbox, followers, inbox and `WebFinger`.
pub(super) struct Inbox;

impl Inbox {
    pub(super) async fn outbox(f: web::Data<Forum>, path: web::Path<String>) -> HttpResponse {
        let Some(origin) = f.federating() else {
            return HttpResponse::NotFound().finish();
        };
        let name = path.into_inner();
        let n = name.clone();
        match Forms::blocking(&f, move |f| f.store.articles(&n, 0)).await {
            Ok(list) => {
                let actor = Actor {
                    origin: &origin,
                    name: &name,
                };
                Blogs::activity_json(&actor.outbox_document(&list))
            }
            Err(_) => HttpResponse::NotFound().finish(),
        }
    }

    pub(super) async fn followers(f: web::Data<Forum>, path: web::Path<String>) -> HttpResponse {
        let Some(origin) = f.federating() else {
            return HttpResponse::NotFound().finish();
        };
        let name = path.into_inner();
        let n = name.clone();
        match Forms::blocking(&f, move |f| f.store.followers(&n)).await {
            Ok(list) => {
                let actor = Actor {
                    origin: &origin,
                    name: &name,
                };
                Blogs::activity_json(&actor.followers_document(list.len()))
            }
            Err(_) => HttpResponse::NotFound().finish(),
        }
    }

    pub(super) async fn webfinger(f: web::Data<Forum>, req: HttpRequest) -> HttpResponse {
        let (Some(origin), Some(host)) = (f.federating(), f.public_host()) else {
            return HttpResponse::NotFound().finish();
        };
        let resource = Query::value(req.query_string(), "resource").unwrap_or_default();
        let Some(name) = ap::WebFinger::name(&resource, &host).map(str::to_string) else {
            return HttpResponse::NotFound().finish();
        };
        let n = name.clone();
        if !matches!(
            Forms::blocking(&f, move |f| f.store.known(&n)).await,
            Ok(true)
        ) {
            return HttpResponse::NotFound().finish();
        }
        HttpResponse::Ok()
            .content_type("application/jrd+json")
            .insert_header(("access-control-allow-origin", "*"))
            .body(ap::WebFinger::document(&origin, &host, &name).to_string())
    }

    /// `POST /blog/<name>/inbox`: what another server sends this blog. Only a
    /// request signed by the actor it names is taken.
    pub(super) async fn inbox(
        f: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<String>,
        body: web::Bytes,
    ) -> HttpResponse {
        let Some(origin) = f.federating() else {
            return HttpResponse::ServiceUnavailable().finish();
        };
        let name = path.into_inner();
        if body.len() > ap::Document::Largest.bytes() {
            return HttpResponse::PayloadTooLarge().finish();
        }
        let Some(sig) = ap::Signatures::parse_signature(Requests::header(&req, "signature")) else {
            return HttpResponse::Unauthorized().body("no signature");
        };
        let headers: Vec<(&str, String)> = req
            .headers()
            .iter()
            .filter_map(|(k, v)| Some((k.as_str(), v.to_str().ok()?.to_string())))
            .collect();
        let headers: Vec<(String, String)> = headers
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect();
        let path_q = match req.query_string() {
            "" => req.path().to_string(),
            q => format!("{}?{q}", req.path()),
        };
        let result = Forms::blocking(&f, move |f| {
            if !f.store.known(&name)? {
                return Err(Error::NotFound);
            }
            let activity: Value =
                serde_json::from_slice(&body).map_err(|_| Error::Invalid("not JSON".into()))?;
            let (pem, actor) = ap::Remote::key_of(|url| f.net.fetch(url), &sig.key_id)?;
            let hs: Vec<(&str, String)> = headers
                .iter()
                .map(|(k, v)| (k.as_str(), v.clone()))
                .collect();
            ap::Signatures::verify(&sig, &pem, &path_q, &hs, &body, store::Text::now())?;
            Incoming::from_signer(&activity, &actor)?;
            Inbox::receive(f, &origin, &name, &activity, &actor)
        })
        .await;
        match result {
            Ok(()) => HttpResponse::Accepted().finish(),
            Err(Error::NotFound) => HttpResponse::NotFound().finish(),
            Err(e) => {
                tracing::info!(error = %e, "inbox refused an activity");
                HttpResponse::BadRequest().body(e.to_string())
            }
        }
    }

    /// One activity from another server, its signature checked.
    pub(super) fn receive(
        f: &Forum,
        origin: &str,
        name: &str,
        activity: &Value,
        actor: &Value,
    ) -> store::Result<()> {
        let me = Actor { origin, name };
        let actor_id = actor["id"].as_str().unwrap_or_default();
        match Incoming::read(&me, activity, actor)? {
            Incoming::Follow { inbox } => {
                f.store.follow(name, actor_id, &inbox)?;
                let accept = me.accept(activity, store::Text::now());
                f.store.queue(name, &[inbox], &accept.to_string())
            }
            Incoming::Unfollow => f.store.unfollow(name, actor_id),
            Incoming::Reply { slug } => {
                let article = f.store.article(name, &slug)?;
                let reply = Reply::read(activity, actor)?;
                f.store
                    .comment(
                        &reply.who,
                        &Reference::article(name, &slug),
                        &article.title,
                        &me.post(&slug),
                        &reply.text,
                        Some(reply.note),
                    )
                    .map(|_| ())
            }
            Incoming::Delete { note } => f.store.delete_remote(&note, actor_id),
            Incoming::Nothing => Ok(()),
        }
    }
}
