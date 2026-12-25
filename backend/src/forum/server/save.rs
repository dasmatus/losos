use super::{
    page, store, web, ArticleForm, Articles, Blogs, BodyForm, Forms, Forum, Frames, HttpRequest,
    HttpResponse,
};
use losos_forum_core::reference::Reference;

/// Saving, removing and commenting on articles.
pub(super) struct Saving;

impl Saving {
    pub(super) async fn save_article(
        f: web::Data<Forum>,
        req: HttpRequest,
        name: String,
        slug: Option<String>,
        form: ArticleForm,
    ) -> HttpResponse {
        let who = match Forms::writer(&f, &req) {
            Ok(w) => w,
            Err(r) => return *r,
        };
        if who.name != name {
            return Frames::no_store(HttpResponse::Forbidden()).body("only your own blog");
        }
        let back_to = match &slug {
            Some(s) => format!("{}/edit", page::Links::article(&name, s)),
            None => format!("{}/new", page::Links::blog(&name)),
        };
        let result = Forms::blocking(&f, move |f| {
            let wanted = form.wanted(slug);
            let (a, fresh) = f.store.publish(
                &who,
                wanted.as_deref(),
                &form.title,
                &form.summary,
                &form.body,
            )?;
            let kind = if fresh { "Create" } else { "Update" };
            if let Err(e) = Articles::announce(f, &who.name, |actor| actor.activity(kind, &a)) {
                tracing::warn!(error = %e, "the post was saved but not sent to followers");
            }
            Ok(a)
        })
        .await;
        match result {
            Ok(a) => Forms::back(&page::Links::article(&name, &a.slug), Ok("saved")),
            Err(e) => Forms::back(&back_to, Err(e)),
        }
    }

    pub(super) async fn unpublish(
        f: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<(String, String)>,
    ) -> HttpResponse {
        let who = match Forms::writer(&f, &req) {
            Ok(w) => w,
            Err(r) => return *r,
        };
        let (name, slug) = path.into_inner();
        let (n, s) = (name.clone(), slug.clone());
        let result = Forms::blocking(&f, move |f| {
            f.store.unpublish(&who, &n, &s)?;
            if let Err(e) = Articles::announce(f, &n, |actor| actor.delete(&s, store::Text::now()))
            {
                tracing::warn!(error = %e, "the post was taken down but followers were not told");
            }
            Ok(())
        })
        .await;
        match result {
            Ok(()) => Forms::back(&page::Links::blog(&name), Ok("removed")),
            Err(e) => Forms::back(&page::Links::article(&name, &slug), Err(e)),
        }
    }

    pub(super) async fn comment(
        f: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<(String, String)>,
        form: web::Form<BodyForm>,
    ) -> HttpResponse {
        let who = match Forms::writer(&f, &req) {
            Ok(w) => w,
            Err(r) => return *r,
        };
        let (name, slug) = path.into_inner();
        let url = format!(
            "{}{}",
            f.federating().unwrap_or_else(|| Blogs::origin(&req)),
            page::Links::article(&name, &slug)
        );
        let (n, s) = (name.clone(), slug.clone());
        let body = form.into_inner().body;
        let result = Forms::blocking(&f, move |f| {
            let a = f.store.article(&n, &s)?;
            f.store.comment(
                &who,
                &Reference::article(&n, &s),
                &a.title,
                &url,
                &body,
                None,
            )
        })
        .await;
        let here = page::Links::article(&name, &slug);
        match result {
            Ok((_, p)) => Forms::see_other(&format!("{here}#p{}", p.id)),
            Err(e) => Forms::back(&format!("{here}#comments"), Err(e)),
        }
    }
}
