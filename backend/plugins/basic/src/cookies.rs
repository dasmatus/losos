//! The cookies nginx hands the plugin, one header each.

use crate::host::Forwarded;
use crate::settings::Mine;
use crate::setup::Progress;
use alloc::string::{String, ToString};
use losos_page::shell::Prefs;
use losos_plugin::{Request, Response};

/// The cookies nginx hands over, one header each.
pub(crate) struct Cookies {
    pub(crate) prefs: Prefs,
    pub(crate) flash: Option<String>,
    pub(crate) job: Option<Mine>,
    pub(crate) session: Option<String>,
    /// How far this browser is through the first run.
    pub(crate) setup: Option<Progress>,
    /// The spare key, which only the first run is given.
    pub(crate) spare: Option<String>,
}

impl Cookies {
    pub(crate) fn of(req: &Request) -> Cookies {
        let read = |name: &str| {
            req.header(name)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
        };
        Cookies {
            prefs: Prefs::parse(&read("x-losos-basic-prefs").unwrap_or_default()),
            flash: read("x-losos-basic-flash").filter(|flash| flash.len() <= 512),
            job: read("x-losos-basic-job").and_then(|job| Mine::parse(&job)),
            session: read("x-losos-login-session"),
            setup: read("x-losos-basic-setup").and_then(|value| Progress::parse(&value)),
            spare: read("x-losos-basic-spare")
                .filter(|key| key.len() == 64 && key.bytes().all(|byte| byte.is_ascii_hexdigit())),
        }
    }

    /// The answer's cookies as the browser will keep them: on a page over
    /// plain http, where setup may stay, it drops one marked `Secure`. The
    /// page's own lose the mark there; LosOS Login's never does.
    pub(crate) fn sendable(mut resp: Response, from: &Forwarded) -> Response {
        if from.proto == "http" {
            for (name, value) in &mut resp.headers {
                let own = value.starts_with("losos_basic") || value.starts_with("losos_spare=");
                if name == "set-cookie" && own {
                    *value = value.replace("; Secure", "");
                }
            }
        }
        resp
    }
}
