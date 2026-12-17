use super::{ap, store, web, Actor, Blogs, Error, Forms, Forum, HttpRequest};
use super::{HttpResponse, Person, Requests, Value};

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
        let resource = url::form_urlencoded::parse(req.query_string().as_bytes())
            .find(|(k, _)| k == "resource")
            .map(|(_, v)| v.into_owned())
            .unwrap_or_default();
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
            let (pem, actor) = ap::Remote::key_of(f.net.as_ref(), &sig.key_id)?;
            let hs: Vec<(&str, String)> = headers
                .iter()
                .map(|(k, v)| (k.as_str(), v.clone()))
                .collect();
            ap::Signatures::verify(&sig, &pem, &path_q, &hs, &body, store::Text::now())?;
            if activity["actor"].as_str() != actor["id"].as_str() {
                return Err(Error::Invalid("the activity is not from the signer".into()));
            }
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
        match activity["type"].as_str() {
            Some("Follow") if activity["object"].as_str() == Some(me.id().as_str()) => {
                let inbox = ap::Remote::inbox_of(actor)
                    .ok_or_else(|| Error::Invalid("the follower has no inbox".into()))?;
                f.store.follow(name, actor_id, &inbox)?;
                let accept = me.accept(activity);
                f.store.queue(name, &[inbox], &accept.to_string())
            }
            Some("Undo") if activity["object"]["type"].as_str() == Some("Follow") => {
                f.store.unfollow(name, actor_id)
            }
            Some("Create") => {
                let note = &activity["object"];
                let Some(reply_to) = note["inReplyTo"].as_str() else {
                    return Ok(());
                };
                // A reply to one of this person's posts: the post's address is
                // `<actor>/<slug>`.
                let Some(slug) = reply_to.strip_prefix(&format!("{}/", me.id())) else {
                    return Ok(());
                };
                let article = f.store.article(name, slug)?;
                let note_id = note["id"]
                    .as_str()
                    .ok_or_else(|| Error::Invalid("the note has no id".into()))?;
                if note["attributedTo"].as_str() != Some(actor_id) {
                    return Err(Error::Invalid("the note is someone else's".into()));
                }
                let text = ap::Remote::text_of(note["content"].as_str().unwrap_or_default());
                let who = Person {
                    name: ap::Remote::handle_of(actor),
                    admin: false,
                };
                f.store
                    .comment(
                        &who,
                        &Inbox::comment_ref(name, slug),
                        &article.title,
                        &me.post(slug),
                        &text,
                        Some(store::Federated {
                            note: note_id,
                            actor: actor_id,
                        }),
                    )
                    .map(|_| ())
            }
            Some("Delete") => {
                let id = activity["object"]["id"]
                    .as_str()
                    .or_else(|| activity["object"].as_str())
                    .unwrap_or_default();
                f.store.delete_remote(id, actor_id)
            }
            _ => Ok(()),
        }
    }

    /// The Forum reference of a blog post's comments.
    #[must_use]
    pub(super) fn comment_ref(name: &str, slug: &str) -> String {
        format!("blog:{name}/{slug}")
    }
}
