//! The cookies nginx hands the plugin, one header each.

use crate::settings::Mine;
use losos_page::shell::Prefs;
use losos_plugin::Request;

/// The cookies nginx hands over, one header each.
pub(crate) struct Cookies {
    pub(crate) prefs: Prefs,
    pub(crate) flash: Option<String>,
    pub(crate) job: Option<Mine>,
    pub(crate) session: Option<String>,
}

impl Cookies {
    pub(crate) fn of(req: &Request) -> Cookies {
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
