//! The pages plugin: `/api/pages*`, the pages of the admin UI and the apps
//! as MDX an administrator may change (admin-ui/app/src/pages/README.md).
//! What it keeps and checks is [`model`]; this file is the routes, LosOS's
//! own files under the admin UI's directory (`pages/blocks.json` and the
//! defaults, which the build writes) and the repository, which `git` keeps.
//!
//! Reading the changed pages is for everyone signed in, since everyone sees
//! them; reading a page's source and every write is for administrators,
//! which `backend/sections.json` says and the routes check again.
#![no_std]

extern crate alloc;

use alloc::string::{String, ToString};
use alloc::vec::Vec;

pub mod model;

use losos_plugin::{Lock, Plugin, Principal, Request, Response};
use model::{Author, Invalid, NoSuchPage};

mod git_store;
pub use git_store::GitStore;

/// A name for a commit's author line: no line breaks, no angle brackets.
fn one_line(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control() && *c != '<' && *c != '>')
        .collect::<String>()
        .trim()
        .to_string()
}

fn author(req: &Request) -> Author {
    match &req.caller.principal {
        Principal::Person(p) => Author {
            login: p.name.clone(),
            name: if p.display_name.trim().is_empty() {
                p.name.clone()
            } else {
                p.display_name.clone()
            },
        },
        _ => Author {
            login: req.caller.name().to_string(),
            name: "LosOS spare key".to_string(),
        },
    }
}

/// A command's answer: its JSON, a 400 or 404 with the sentence the editor
/// shows, or a 500 whose detail goes to the journal.
fn answer(result: anyhow::Result<serde_json::Value>) -> Response {
    match result {
        Ok(v) => Response::ok(&v),
        Err(e) => {
            if let Some(why) = e.downcast_ref::<Invalid>() {
                Response::error(400, &why.to_string())
            } else if let Some(none) = e.downcast_ref::<NoSuchPage>() {
                Response::error(404, &none.to_string())
            } else {
                Response::failed(&e)
            }
        }
    }
}

/// Runs a write with the pages' lock held, for administrators only.
fn write(
    req: &Request,
    f: impl FnOnce(&mut GitStore, &Author) -> anyhow::Result<serde_json::Value>,
) -> Response {
    if !req.caller.is_admin() {
        return Response::error(403, "only an administrator may change the pages");
    }
    let who = author(req);
    match Lock::acquire("pages") {
        Ok(_guard) => answer(f(&mut GitStore::from_config(), &who)),
        Err(e) => Response::failed(&e),
    }
}

/// The `source` of a `{"source": "..."}` body.
fn source(req: &Request) -> Option<String> {
    req.json_value()
        .get("source")
        .and_then(|s| s.as_str())
        .map(str::to_string)
}

pub struct PagesPlugin;

impl Plugin for PagesPlugin {
    fn handle(req: Request) -> Response {
        let page = req.param("page").unwrap_or_default().to_string();
        match (req.method.as_str(), req.route.as_str()) {
            ("GET", "/api/pages") => answer(model::cmd_list(&mut GitStore::from_config())),
            ("GET", "/api/pages/style.css") => match model::cmd_style(&mut GitStore::from_config())
            {
                // Versioned by `?v=`, so a change is a new URL.
                Ok(Some(css)) => Response::bytes(200, "text/css; charset=utf-8", css.into_bytes())
                    .header("cache-control", "private, max-age=31536000, immutable")
                    .header("x-content-type-options", "nosniff"),
                Ok(None) => Response::error(404, "no stylesheet"),
                Err(e) => Response::failed(&e),
            },
            ("PUT", "/api/pages/style.css") => match source(&req) {
                Some(css) => write(&req, |s, who| model::cmd_put_style(s, &css, who)),
                None => Response::error(400, r#"body must be JSON: {"source": "..."}"#),
            },
            ("DELETE", "/api/pages/style.css") => {
                write(&req, |s, who| model::cmd_reset_style(s, who))
            }
            ("GET", "/api/pages/{page}") => {
                if !req.caller.is_admin() {
                    return Response::error(403, "only an administrator may read a page's source");
                }
                answer(model::cmd_get(&mut GitStore::from_config(), &page))
            }
            ("PUT", "/api/pages/{page}") => match source(&req) {
                Some(text) => write(&req, |s, who| model::cmd_put(s, &page, &text, who)),
                None => Response::error(400, r#"body must be JSON: {"source": "..."}"#),
            },
            ("DELETE", "/api/pages/{page}") => {
                write(&req, |s, who| model::cmd_reset(s, &page, who))
            }
            _ => Response::error(404, "not found"),
        }
    }
}

losos_plugin::export!(PagesPlugin);
