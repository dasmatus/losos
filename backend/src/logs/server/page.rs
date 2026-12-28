//! `GET /basic/settings/logs` and its download: the pane for a browser
//! without JavaScript.

use super::files::Files;
use super::Reader;
use crate::logs::lososd::Answer;
use actix_web::http::{header, StatusCode};
use actix_web::{web, HttpRequest, HttpResponse};
use losos_logs::Limit;
use losos_logs_core::{Asked, Caller, Look, Screen, Shown};
use losos_page::html::Html;
use losos_page::i18n::{Locale, Messages};
use losos_page::logs::{Filter, PATH};
use losos_page::shell::Assets;

/// The pane's routes.
pub(super) struct LogPage;

impl LogPage {
    pub(super) async fn view(reader: web::Data<Reader>, req: HttpRequest) -> HttpResponse {
        let screen = Self::screen(&reader, &req);
        let caller = reader.caller(&req);
        let asked = Self::ask(&reader, &req, &caller, screen.messages()).await;
        if caller == Caller::Nobody {
            let login = asked.up() && reader.gate().identity();
            return Self::html(StatusCode::UNAUTHORIZED, screen.sign_in(login, false));
        }
        if !asked.me().admin() {
            let denied = screen.denied(&asked, reader.office);
            return Self::html(StatusCode::FORBIDDEN, denied);
        }
        let (filter, shown) = Self::read(&reader, req.query_string(), &screen).await;
        let sources = reader.logs.catalogue().ids();
        let page = screen.lines(&asked, reader.office, &filter, sources, &shown);
        Self::html(StatusCode::OK, page)
    }

    pub(super) async fn download(reader: web::Data<Reader>, req: HttpRequest) -> HttpResponse {
        let caller = reader.caller(&req);
        if caller == Caller::Nobody {
            return Reader::no_store(HttpResponse::SeeOther())
                .insert_header((header::LOCATION, PATH))
                .finish();
        }
        // lososd's word, when it gives one, on whether they are an administrator.
        let wordless = Messages::from_pairs(Locale::En, &[]);
        let asked = Self::ask(&reader, &req, &caller, &wordless).await;
        if !asked.me().admin() {
            return Reader::no_store(HttpResponse::Forbidden()).body("administrators only\n");
        }
        Files::unchecked(&reader, &req).await
    }

    /// The page `req` asks for, in its own language.
    pub(super) fn screen(reader: &Reader, req: &HttpRequest) -> Screen {
        let header = |name| Reader::header(req, name);
        let look = Look::read(
            header("x-losos-basic-prefs"),
            header("accept-language"),
            req.query_string(),
        );
        let messages = reader.messages(look.locale());
        Screen::new(look, messages, reader.assets())
    }

    pub(super) fn html(status: StatusCode, body: Html) -> HttpResponse {
        Reader::no_store(HttpResponse::build(status))
            .content_type("text/html; charset=utf-8")
            .body(body.into_string())
    }

    /// What lososd says about `caller`, on a blocking thread.
    async fn ask(
        reader: &web::Data<Reader>,
        req: &HttpRequest,
        caller: &Caller,
        messages: &Messages,
    ) -> Asked {
        let headers = caller.headers(
            Reader::header(req, "x-real-ip"),
            reader.gate().key().as_ref(),
        );
        let answers = Reader::blocking(reader, move |reader| {
            let lososd = reader.lososd.as_ref()?;
            let me = lososd.get("/api/me", &headers);
            let pins = matches!(me, Answer::Json(_)).then(|| lososd.get("/api/pins", &headers));
            Some((me, pins))
        });
        let answers = answers.await.ok().flatten();
        let (me, pins) = answers.unwrap_or((Answer::Down, None));
        Asked::read(caller, &me, pins.as_ref(), messages)
    }

    /// The lines `query` asks for. A query that is no filter reads as the
    /// pane's first lines, and says so.
    async fn read(reader: &web::Data<Reader>, query: &str, screen: &Screen) -> (Filter, Shown) {
        let logs = reader.logs();
        let (wanted, shown) = if let Ok(wanted) = logs.params(query, Limit::Page) {
            (wanted, Shown::default())
        } else {
            let usual = logs.params("", Limit::Page);
            let usual = usual.unwrap_or_else(|_| unreachable!("no query is a filter"));
            (usual, screen.bad_filter())
        };
        let filter = Reader::shown(&wanted.filter);
        let Ok(query) = wanted.query(logs.catalogue()) else {
            return (filter, screen.bad_filter());
        };
        let page = Reader::blocking(reader, move |reader| reader.logs.search(&query)).await;
        let shown = match page.and_then(|page| page) {
            Ok(page) => {
                let lines = page.entries.iter().map(Reader::line).collect();
                shown.with_lines(lines, page.older)
            }
            Err(why) => Shown::because(why),
        };
        (filter, shown)
    }
}

impl Reader {
    /// The header `name` of `req`, empty when there is none.
    pub(super) fn header<'req>(req: &'req HttpRequest, name: &str) -> &'req str {
        let value = req.headers().get(name);
        let text = value.and_then(|value| value.to_str().ok());
        text.map_or("", str::trim)
    }

    fn ui_file(&self, name: &str) -> Option<Vec<u8>> {
        std::fs::read(self.ui_dir.as_ref()?.join(name)).ok()
    }

    /// The catalogue in `locale`, else in English, else none.
    fn messages(&self, locale: Locale) -> Messages {
        let found = [locale, Locale::En].into_iter().find_map(|locale| {
            let file = self.ui_file(&format!("basic/messages.{}.json", locale.code()))?;
            Some(Messages::parse(locale, &file))
        });
        found.unwrap_or_else(|| Messages::from_pairs(locale, &[]))
    }

    fn assets(&self) -> Assets {
        let index = self.ui_file("index.html");
        index.map_or_default(|index| Assets::from_index(&String::from_utf8_lossy(&index)))
    }
}
