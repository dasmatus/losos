use super::{
    header, nav, shell, web, Answer, Ctx, Forum, Frame, Header, Html, HttpRequest, HttpResponse,
    Locale, Me, Prefs, Requests, ShellPerson, StatusCode,
};
use losos_forum_core::{outcome::Outcome, request::Origins};
use losos_page::pin_links::PinLinks;

// ── Page plumbing ─────────────────────────────────────────────────────────

/// The page frame around every view.
pub(super) struct Frames;

impl Frames {
    pub(super) fn ctx(f: &Forum, req: &HttpRequest) -> Ctx {
        let prefs = Prefs::parse(Requests::header(req, "x-losos-basic-prefs"));
        let locale = prefs.lang().unwrap_or_else(|| {
            Locale::from_accept_language(Requests::header(req, "accept-language"))
        });
        let m = f.messages(locale);
        let flash = Outcome::read(req.query_string()).map(|outcome| match outcome {
            Outcome::Done(what) => ("ok", m.t(&format!("forum.done.{what}"))),
            Outcome::Failed(detail) => ("crit", m.tv("forum.failed", &[("detail", detail.into())])),
        });
        Ctx::build()
            .m(m)
            .prefs(prefs)
            .assets(f.assets())
            .here(req.path().to_string())
            .who(f.person(req))
            .gate(f.gate())
            .flash(flash)
            .done()
    }

    pub(super) fn closed_text(c: &Ctx) -> Option<String> {
        c.gate().closed_message().map(|key| c.m().t(&key))
    }

    pub(super) fn no_store(
        mut b: actix_web::HttpResponseBuilder,
    ) -> actix_web::HttpResponseBuilder {
        b.insert_header((header::CACHE_CONTROL, "no-store"))
            .insert_header(("x-content-type-options", "nosniff"));
        b
    }

    /// The frame around a page: the admin UI's sidebar for a person of the
    /// box, the top bar alone for a visitor.
    pub(super) async fn render(
        f: &web::Data<Forum>,
        req: &HttpRequest,
        c: &Ctx,
        title: &str,
        page_name: &str,
        status: StatusCode,
        main: Html,
    ) -> HttpResponse {
        let (me, pins) = match (c.who(), f.lososd.clone()) {
            (Some(p), Some(lososd)) => {
                let headers = [
                    ("Remote-User", p.name().clone()),
                    (
                        "Remote-Groups",
                        Requests::header(req, Header::Groups.name()).to_string(),
                    ),
                    ("X-Real-IP", Requests::header(req, "x-real-ip").to_string()),
                ];
                let asked = web::block(move || {
                    let h: Vec<(&str, String)> =
                        headers.iter().map(|(k, v)| (*k, v.clone())).collect();
                    let me = lososd.get("/api/me", &h);
                    let pins = matches!(me, Answer::Json(_)).then(|| lososd.get("/api/pins", &h));
                    (me, pins)
                })
                .await;
                match asked {
                    Ok((Answer::Json(v), pins)) => (
                        Some(Me::from_json(&v)),
                        pins.and_then(|p| match p {
                            Answer::Json(p) => Some(PinLinks::new(c.m()).of(&p)),
                            _ => None,
                        }),
                    ),
                    other => {
                        tracing::info!(answer = ?other.map(|(me, _)| me), "lososd did not say who this is; drawing a plain sidebar");
                        (
                            Some(
                                Me::default()
                                    .with_name(Some(p.name().clone()))
                                    .with_admin(p.admin()),
                            ),
                            None,
                        )
                    }
                }
            }
            (Some(p), None) => (
                Some(
                    Me::default()
                        .with_name(Some(p.name().clone()))
                        .with_admin(p.admin()),
                ),
                None,
            ),
            (None, _) => (None, None),
        };
        let nav_entries = me.as_ref().map_or_default(|me| {
            Frames::spa_links(nav::nav(
                me,
                c.m(),
                c.here().trim_end_matches('/'),
                f.office && !me.locked(),
            ))
        });
        let person: Option<ShellPerson> = me.as_ref().map(|me| me.person(c.m()));
        let pins = pins.map(Frames::spa_links);
        let full_title = format!("{title} · LosOS");
        let frame = Frame::build()
            .m(c.m())
            .assets(c.assets())
            .prefs(c.prefs())
            .here(c.here())
            .title(&full_title)
            .person(person.as_ref())
            .nav(&nav_entries)
            .tabs(nav::TABS)
            .rail_moved(false)
            .refresh(None)
            .pins(pins.as_deref())
            .page(Some(page_name))
            .box_name(Origins::box_name(Requests::header(req, "host")))
            .done();
        Frames::no_store(HttpResponse::build(status))
            .content_type("text/html; charset=utf-8")
            .body(shell::page(&frame, main).into_string())
    }

    /// The sidebar's links as the script pages' addresses: a person reading
    /// the Forum with JavaScript goes back to the admin UI itself, and one
    /// without is sent on to /basic/ by that page.
    pub(super) fn spa_links(entries: Vec<shell::NavEntry>) -> Vec<shell::NavEntry> {
        entries
            .into_iter()
            .map(|mut e| {
                let strip = |h: &mut Option<String>| {
                    if let Some(rest) = h.as_deref().and_then(|v| v.strip_prefix(shell::BASE)) {
                        *h = Some(if rest.is_empty() {
                            "/".to_string()
                        } else {
                            rest.to_string()
                        });
                    }
                };
                strip(e.href_mut());
                strip(e.rail_href_mut());
                e.set_children(Frames::spa_links(e.children().clone()));
                e
            })
            .collect()
    }
}
