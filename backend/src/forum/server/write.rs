use super::{
    page, store, web, BodyForm, CategoryForm, Forms, Forum, HttpRequest, HttpResponse,
    ModerateForm, TopicForm,
};

/// The Forum's form posts: topics, replies, moderation.
pub(super) struct Writing;

impl Writing {
    pub(super) async fn add_category(
        f: web::Data<Forum>,
        req: HttpRequest,
        form: web::Form<CategoryForm>,
    ) -> HttpResponse {
        let who = match Forms::writer(&f, &req) {
            Ok(w) => w,
            Err(r) => return *r,
        };
        let form = form.into_inner();
        match Forms::blocking(&f, move |f| {
            f.store
                .add_category(&who, &form.slug, &form.name, &form.description, &form.kind)
        })
        .await
        {
            Ok(cat) => Forms::see_other(&page::Links::category(&cat.slug)),
            Err(e) => Forms::back("/forum/", Err(e)),
        }
    }

    pub(super) async fn start_topic(
        f: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<String>,
        form: web::Form<TopicForm>,
    ) -> HttpResponse {
        let who = match Forms::writer(&f, &req) {
            Ok(w) => w,
            Err(r) => return *r,
        };
        let slug = path.into_inner();
        let form = form.into_inner();
        let s = slug.clone();
        match Forms::blocking(&f, move |f| {
            f.store.start_topic(&who, &s, &form.title, &form.body)
        })
        .await
        {
            Ok(t) => Forms::see_other(&page::Links::topic(t.id)),
            Err(e) => Forms::back(&page::Links::category(&slug), Err(e)),
        }
    }

    pub(super) async fn say(
        f: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<String>,
        form: web::Form<BodyForm>,
    ) -> HttpResponse {
        let who = match Forms::writer(&f, &req) {
            Ok(w) => w,
            Err(r) => return *r,
        };
        let slug = path.into_inner();
        let s = slug.clone();
        let body = form.into_inner().body;
        match Forms::blocking(&f, move |f| f.store.say(&who, &s, &body)).await {
            Ok(p) => Forms::see_other(&format!("{}#p{}", page::Links::category(&slug), p.id)),
            Err(e) => Forms::back(&page::Links::category(&slug), Err(e)),
        }
    }

    pub(super) async fn delete_message(
        f: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<(String, i64)>,
    ) -> HttpResponse {
        let who = match Forms::writer(&f, &req) {
            Ok(w) => w,
            Err(r) => return *r,
        };
        let (slug, post) = path.into_inner();
        let result = Forms::blocking(&f, move |f| f.store.delete_post(&who, post)).await;
        Forms::back(&page::Links::category(&slug), result.map(|_| "removed"))
    }

    pub(super) async fn reply(
        f: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<i64>,
        form: web::Form<BodyForm>,
    ) -> HttpResponse {
        let who = match Forms::writer(&f, &req) {
            Ok(w) => w,
            Err(r) => return *r,
        };
        let id = path.into_inner();
        let body = form.into_inner().body;
        match Forms::blocking(&f, move |f| {
            let p = f.store.reply(&who, id, &body)?;
            let count = f.store.topic(id)?.replies + 1;
            Ok((p, count))
        })
        .await
        {
            Ok((p, count)) => {
                let last = (usize::try_from(count).unwrap_or(1).saturating_sub(1))
                    / store::Limit::Page.size();
                let page_q = if last == 0 {
                    String::new()
                } else {
                    format!("?page={last}")
                };
                Forms::see_other(&format!("{}{page_q}#p{}", page::Links::topic(id), p.id))
            }
            Err(e) => Forms::back(&page::Links::topic(id), Err(e)),
        }
    }

    pub(super) async fn moderate(
        f: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<i64>,
        form: web::Form<ModerateForm>,
    ) -> HttpResponse {
        let who = match Forms::writer(&f, &req) {
            Ok(w) => w,
            Err(r) => return *r,
        };
        let id = path.into_inner();
        let form = form.into_inner();
        let flag = |v: Option<String>| v.map(|v| v == "1");
        let result = Forms::blocking(&f, move |f| {
            f.store
                .moderate(&who, id, flag(form.pinned), flag(form.locked))
        })
        .await;
        Forms::back(&page::Links::topic(id), result.map(|_| "saved"))
    }

    pub(super) async fn edit_post(
        f: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<(i64, i64)>,
        form: web::Form<BodyForm>,
    ) -> HttpResponse {
        let who = match Forms::writer(&f, &req) {
            Ok(w) => w,
            Err(r) => return *r,
        };
        let (id, post) = path.into_inner();
        let body = form.into_inner().body;
        let result = Forms::blocking(&f, move |f| f.store.edit(&who, post, &body)).await;
        Forms::back(
            &format!("{}#p{post}", page::Links::topic(id)),
            result.map(|_| "saved"),
        )
    }

    pub(super) async fn delete_post(
        f: web::Data<Forum>,
        req: HttpRequest,
        path: web::Path<(i64, i64)>,
    ) -> HttpResponse {
        let who = match Forms::writer(&f, &req) {
            Ok(w) => w,
            Err(r) => return *r,
        };
        let (id, post) = path.into_inner();
        let result = Forms::blocking(&f, move |f| {
            f.store.delete_post(&who, post)?;
            Ok(f.store.topic(id).is_ok())
        })
        .await;
        match result {
            Ok(true) => Forms::back(&page::Links::topic(id), Ok("removed")),
            Ok(false) => Forms::back("/forum/", Ok("removed")),
            Err(e) => Forms::back(&page::Links::topic(id), Err(e)),
        }
    }
}
