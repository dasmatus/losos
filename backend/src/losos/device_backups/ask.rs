//! The body of `POST /api/devices/backups`: the computer's name, and which
//! one credential to make when not both; another `only` is refused.

use actix_web::error::InternalError;
use actix_web::{web, HttpResponse};
use serde::Deserialize;

/// Which credential `only` names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Only {
    Cloud,
    Repos,
}

/// What the computer asked for.
#[derive(Debug, Deserialize, losos_fields::Fields)]
#[fields(get(device))]
pub struct Ask {
    device: String,
    #[serde(default)]
    only: Option<Only>,
}

/// The most bytes the body may carry: a name and one word.
#[repr(u32)]
enum Body {
    MostBytes = 4096,
}

impl Ask {
    /// The refusal of a body without this shape.
    #[must_use]
    pub fn shape() -> &'static str {
        r#"body must be JSON: {"device": "...", "only": "cloud" | "repos"}"#
    }

    /// Typed body only, capped, and refused with the shape named.
    #[must_use]
    pub fn config() -> web::JsonConfig {
        web::JsonConfig::default()
            .limit(Body::MostBytes as usize)
            .error_handler(|e, _| {
                let answer =
                    HttpResponse::BadRequest().json(serde_json::json!({ "error": Self::shape() }));
                InternalError::from_response(e, answer).into()
            })
    }

    /// `only` as [`super::Backups::mint`] takes it.
    #[must_use]
    pub fn only(&self) -> Option<&'static str> {
        self.only.map(|only| match only {
            Only::Cloud => "cloud",
            Only::Repos => "repos",
        })
    }
}
