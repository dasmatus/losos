//! Who a page request is from, and what LosOS Repos lets them do.

use super::Page;
use crate::ci::dispatch::Ci;
use actix_web::HttpRequest;
use losos_ci_core::page::{Asker, Rights};

impl Page {
    pub(super) fn asker(req: &HttpRequest) -> Asker {
        Asker::read(|name| {
            let value = req.headers().get(name);
            value.and_then(|value| value.to_str().ok()).unwrap_or("")
        })
    }

    /// What `who` may do in `owner`/`repo`.
    pub(super) fn rights(ci: &Ci, who: &Asker, owner: &str, repo: &str) -> Rights {
        if who.admin() {
            return who.rights(None);
        }
        let info = ci.forge().info(owner, repo, who.account(), "");
        who.rights(info.as_ref().ok())
    }
}
