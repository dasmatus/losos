//! The choices a visitor makes before signing in: the theme, the language,
//! the sidebar's width and the notices put away.

use crate::{web, Cookies};
use alloc::string::ToString;
use losos_page::i18n::Locale;
use losos_page::shell;
use losos_plugin::{Request, Response};

/// `POST /basic/prefs`.
pub(crate) struct Choices;

impl Choices {
    /// `POST /basic/prefs`: the theme, the language, the rail, a notice put
    /// away. Back to the page it came from.
    pub(crate) fn save(req: &Request, cookies: &Cookies) -> Response {
        let form = web::form(&req.body);
        let mut prefs = cookies.prefs().clone();
        let mut moved = false;
        if let Some(theme) = web::field(&form, "theme").and_then(shell::Theme::from_code) {
            prefs.set_theme(theme);
        }
        if let Some(lang) = web::field(&form, "lang") {
            prefs.set_lang(Locale::from_code(lang));
        }
        if let Some(rail) = web::field(&form, "rail") {
            let to = rail == "1";
            moved = to != prefs.rail();
            prefs.set_rail(to);
        }
        if let Some(off) = web::field(&form, "off")
            .filter(|word| !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_lowercase()))
        {
            if !prefs.is_off(off) {
                prefs.off_mut().push(off.to_string());
            }
        }
        let mut resp = web::see_other(&web::safe_back(web::field(&form, "back")))
            .header("set-cookie", &web::prefs_cookie(&prefs.encode()));
        if moved {
            resp = resp.header("set-cookie", &web::flash_cookie("rail"));
        }
        resp
    }
}
