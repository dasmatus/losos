//! The admin pages for a browser that runs no JavaScript, at `/basic/`.
//!
//! nginx sends a page there from the script page's `<noscript>`, and maps
//! `/basic/…` onto this plugin's `/api/basic/…` routes. Every page is drawn
//! here in the script page's own markup and stylesheet ([`losos_page`]),
//! reads and changes the box through lososd's routes as the person signed
//! in ([`host`]), and works by links and forms alone: menus are `<details>`,
//! dialogs open from a checkbox's label, and what moves, moves in CSS.

pub mod custom;
pub mod format;
pub mod host;
pub mod pages;
pub mod problems;
pub mod settings;
pub mod signin;
pub mod view;
mod visit;
pub mod web;

use host::{Host, Real};
use losos_page::i18n::{Locale, Messages, Var};
use losos_page::shell::{self, Prefs};
use losos_plugin::{Plugin, Request, Response};
use settings::Mine;
use std::fmt::Write as _;

pub struct Basic;

impl Plugin for Basic {
    fn handle(req: Request) -> Response {
        let mut host = Real {
            caller: req.caller.clone(),
        };
        handle_with(&mut host, &req, losos_plugin::clock::now())
    }
}

losos_plugin::export!(Basic);

/// The cookies nginx hands over, one header each.
struct Cookies {
    prefs: Prefs,
    flash: Option<String>,
    job: Option<Mine>,
    session: Option<String>,
}

impl Cookies {
    fn of(req: &Request) -> Cookies {
        let h = |n: &str| {
            req.header(n)
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(str::to_string)
        };
        Cookies {
            prefs: Prefs::parse(&h("x-losos-basic-prefs").unwrap_or_default()),
            flash: h("x-losos-basic-flash").filter(|f| f.len() <= 512),
            job: h("x-losos-basic-job").and_then(|j| Mine::parse(&j)),
            session: h("x-losos-login-session"),
        }
    }
}

/// The page's own address (`/basic/storage`) and the script page's
/// (`/storage`), from the route's (`/api/basic/storage`).
fn addresses(req: &Request) -> (String, String) {
    let rest = req.path.strip_prefix("/api/basic").unwrap_or("/");
    let rest = if rest.is_empty() { "/" } else { rest };
    let path = if rest == "/" {
        "/".to_string()
    } else {
        rest.trim_end_matches('/').to_string()
    };
    (shell::href(&path), path)
}

/// Every route of the manifest. `now` is the clock, in seconds.
pub fn handle_with(host: &mut dyn Host, req: &Request, now: u64) -> Response {
    let cookies = Cookies::of(req);
    if req.method == "POST" && !web::same_site(req) {
        return Response::bytes(
            403,
            "text/plain; charset=utf-8",
            b"This form was sent from another site.".to_vec(),
        );
    }
    let mut resp = match (req.method.as_str(), req.route.as_str()) {
        ("GET", "/api/basic/counts.css") => counts_css(host, req),
        ("GET", "/api/basic/look.css") => look_css(req),
        ("POST", "/api/basic/prefs") => prefs(req, &cookies),
        ("GET", "/api/basic/sign-in") => sign_in_page(host, req, &cookies),
        ("POST", "/api/basic/sign-in" | "/api/basic/sign-in/code" | "/api/basic/sign-in/key") => {
            sign_in(host, req, &cookies)
        }
        ("POST", "/api/basic/sign-out") => {
            signin::sign_out(host, &web::forwarded(req), cookies.session.as_deref())
        }
        (_, "/api/basic/" | "/api/basic/{page}" | "/api/basic/settings/{pane}") => {
            page(host, req, &cookies, now)
        }
        _ => Response::error(404, "not found"),
    };
    // A word for one page only: gone once that page has been drawn.
    let sets_flash = resp
        .headers
        .iter()
        .any(|(k, v)| k == "set-cookie" && v.starts_with("losos_basic_flash="));
    if cookies.flash.is_some() && !sets_flash && req.method == "GET" && resp.status == 200 {
        resp = resp.header("set-cookie", &web::flash_spent());
    }
    resp
}

fn locale_of(req: &Request, prefs: &Prefs) -> Locale {
    view::locale(prefs, req.header("accept-language").unwrap_or_default())
}

/// The plural of "N changes not applied yet" for every N a pane can have,
/// as a counter style the Apply bar's CSS counter is written in.
fn counts_css(host: &mut dyn Host, req: &Request) -> Response {
    let locale = web::query(req, "lang")
        .and_then(|l| Locale::from_code(&l))
        .unwrap_or(Locale::En);
    let m = view::messages(host, locale);
    let symbols: Vec<String> = (1..=24)
        .map(|n| {
            let text = m.tv("settings.applyBar.pending", &[("count", Var::Number(n))]);
            let quoted: String = text
                .chars()
                .map(|c| match c {
                    '"' | '\\' => format!("\\{c}"),
                    c if c.is_control() => " ".to_string(),
                    c => c.to_string(),
                })
                .collect();
            format!("\"{quoted}\"")
        })
        .collect();
    let css = format!(
        "@counter-style basic-pending {{ system: fixed; symbols: {}; fallback: decimal; }}\n",
        symbols.join(" ")
    );
    Response::bytes(200, "text/css; charset=utf-8", css.into_bytes())
        .header("cache-control", "public, max-age=300")
        .header("x-content-type-options", "nosniff")
}

/// The person's background as a stylesheet, from the query the page wrote
/// ([`view::Backdrop::sheet`]); anything else is an empty sheet. Cached:
/// another picture or veil is another address.
fn look_css(req: &Request) -> Response {
    let backdrop = web::query(req, "bg").and_then(|url| {
        let veil = web::query(req, "veil")?.parse().ok()?;
        Some(view::Backdrop { url, veil }).filter(view::Backdrop::sound)
    });
    let css = backdrop.map(|b| b.css()).unwrap_or_default();
    Response::bytes(200, "text/css; charset=utf-8", css.into_bytes())
        .header("cache-control", "private, max-age=31536000, immutable")
        .header("x-content-type-options", "nosniff")
}

/// `POST /basic/prefs`: the theme, the language, the rail, a notice put
/// away. Back to the page it came from.
fn prefs(req: &Request, cookies: &Cookies) -> Response {
    let form = web::form(&req.body);
    let mut prefs = cookies.prefs.clone();
    let mut moved = false;
    if let Some(theme) = web::field(&form, "theme").and_then(shell::Theme::from_code) {
        prefs.theme = theme;
    }
    if let Some(lang) = web::field(&form, "lang") {
        prefs.lang = Locale::from_code(lang);
    }
    if let Some(rail) = web::field(&form, "rail") {
        let to = rail == "1";
        moved = to != prefs.rail;
        prefs.rail = to;
    }
    if let Some(off) = web::field(&form, "off")
        .filter(|o| !o.is_empty() && o.bytes().all(|b| b.is_ascii_lowercase()))
    {
        if !prefs.is_off(off) {
            prefs.off.push(off.to_string());
        }
    }
    let mut resp = web::see_other(&web::safe_back(web::field(&form, "back")))
        .header("set-cookie", &web::prefs_cookie(&prefs.encode()));
    if moved {
        resp = resp.header("set-cookie", &web::flash_cookie("rail"));
    }
    resp
}

fn sign_in_parts(
    host: &mut dyn Host,
    req: &Request,
    cookies: &Cookies,
) -> (Messages, shell::Assets) {
    let locale = locale_of(req, &cookies.prefs);
    let m = view::messages(host, locale);
    let mut assets = view::assets(host);
    assets
        .styles
        .push(format!("/basic/counts.css?lang={}", locale.code()));
    (m, assets)
}

fn sign_in_page(host: &mut dyn Host, req: &Request, cookies: &Cookies) -> Response {
    let next = web::safe_back(web::query(req, "next").as_deref());
    let mode = signin::mode_of(req);
    let fwd = web::forwarded(req);
    // Already in: straight on.
    if mode == signin::Mode::Password {
        if let Some(session) = cookies.session.as_deref() {
            if let Some(a) = host.login("GET", "authz/auth-request", &fwd, Some(session), None) {
                if a.status == 200 {
                    return web::see_other(&next);
                }
            }
        }
    }
    let starting = mode == signin::Mode::Password && !signin::login_up(host, &fwd);
    let (m, assets) = sign_in_parts(host, req, cookies);
    let html = signin::render(&signin::SignInPage {
        m: &m,
        prefs: &cookies.prefs,
        assets: &assets,
        mode,
        next: &next,
        starting,
        problem: None,
        name: "",
    });
    web::page(if starting { 503 } else { 200 }, html)
}

fn sign_in(host: &mut dyn Host, req: &Request, cookies: &Cookies) -> Response {
    let form = web::form(&req.body);
    let fwd = web::forwarded(req);
    let (m, assets) = sign_in_parts(host, req, cookies);
    let outcome = match req.route.as_str() {
        "/api/basic/sign-in/code" => {
            signin::code(host, &fwd, &m, cookies.session.as_deref(), &form)
        }
        "/api/basic/sign-in/key" => signin::key(host, &m, &form),
        _ => signin::password(host, &fwd, &m, &form),
    };
    let next = signin::next_of(&form);
    let name = web::field(&form, "username")
        .unwrap_or_default()
        .to_string();
    let (mode, problem, status, starting) = match outcome {
        signin::Outcome::Go(resp) => return resp,
        signin::Outcome::Again(mode, problem, status) => (mode, Some(problem), status, false),
        signin::Outcome::Down => (signin::Mode::Password, None, 503, true),
    };
    let html = signin::render(&signin::SignInPage {
        m: &m,
        prefs: &cookies.prefs,
        assets: &assets,
        mode,
        next: &next,
        starting,
        problem,
        name: &name,
    });
    web::page(status, html)
}

/// A signed-in page: who is asking, then the change or the page.
fn page(host: &mut dyn Host, req: &Request, cookies: &Cookies, now: u64) -> Response {
    match visit::Visit::open(host, req, cookies, now) {
        Ok(visit) if req.method == "POST" => visit.change(host),
        Ok(mut visit) => visit.show(host),
        Err(resp) => resp,
    }
}

/// A value for a cookie: letters and digits as they are, the rest as
/// `%XX`, at most a few hundred bytes.
pub(crate) fn encode(text: &str) -> String {
    let mut out = String::new();
    for b in text.bytes() {
        if out.len() > 300 {
            break;
        }
        if b.is_ascii_alphanumeric() {
            out.push(b as char);
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

#[cfg(test)]
mod tests;
