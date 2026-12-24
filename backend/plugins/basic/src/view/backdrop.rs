//! The person's background, for the pages without JavaScript.

use alloc::format;
use alloc::string::{String, ToString};
use losos_plugin::Request;
use serde_json::Value;

use crate::web;

/// What sits behind the page, read off `GET /api/look`: the picture's
/// address and the veil over it, or `None` for the plain ground.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backdrop {
    pub url: String,
    /// Percent, 20 to 90.
    pub veil: u8,
    /// A GIF, which plays.
    pub moving: bool,
}

impl Backdrop {
    #[must_use]
    pub fn of(look: &Value) -> Option<Backdrop> {
        let b = &look["background"];
        let url = match b["kind"].as_str()? {
            "shipped" => format!("/backgrounds/{}.svg", b["name"].as_str()?),
            "upload" => b["url"].as_str()?.to_string(),
            _ => return None,
        };
        let veil = u8::try_from(look["veil"].as_u64().unwrap_or(60)).ok()?;
        let backdrop = Backdrop {
            url,
            veil,
            moving: b["contentType"] == "image/gif",
        };
        backdrop.sound().then_some(backdrop)
    }

    /// The one [`Backdrop::sheet`] names, read back off its address.
    #[must_use]
    pub fn from_query(req: &Request) -> Option<Backdrop> {
        let backdrop = Backdrop {
            url: web::query(req, "bg")?,
            veil: web::query(req, "veil")?.parse().ok()?,
            moving: web::query(req, "moving").is_some(),
        };
        backdrop.sound().then_some(backdrop)
    }

    /// An address this page may put in a stylesheet: a shipped picture, or
    /// one of the look plugin's, versioned; a veil in its range.
    #[must_use]
    pub fn sound(&self) -> bool {
        let shipped = self
            .url
            .strip_prefix("/backgrounds/")
            .and_then(|n| n.strip_suffix(".svg"))
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_lowercase()));
        let uploaded = self
            .url
            .strip_prefix("/api/look/background")
            .and_then(|rest| rest.split_once("?v="))
            .is_some_and(|(who, v)| {
                (who.is_empty()
                    || who.strip_prefix('/').is_some_and(|n| {
                        !n.is_empty()
                            && n.bytes().all(|b| {
                                b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b)
                            })
                    }))
                    && !v.is_empty()
                    && v.bytes().all(|b| b.is_ascii_digit())
            });
        (shipped || uploaded) && (20..=90).contains(&self.veil)
    }

    /// The page's stylesheet for it, `/basic/look.css?…`, which says the
    /// same as its query: the page cannot set a style itself.
    #[must_use]
    pub fn sheet(&self) -> String {
        format!(
            "/basic/look.css?bg={}&veil={}{}",
            crate::encode(&self.url),
            self.veil,
            if self.moving { "&moving=1" } else { "" }
        )
    }

    /// styles/index.css's `html.has-bg .losos-shell`, for this picture. A
    /// sheet cannot hold a GIF still, so one is left out for a person who
    /// asked for less motion.
    #[must_use]
    pub fn css(&self) -> String {
        let veil = f64::from(self.veil) / 100.0;
        let rule = format!(
            ":root[data-basic] .losos-shell {{ background-image: linear-gradient(rgba(var(--ground-rgb), {veil}), rgba(var(--ground-rgb), {veil})), url(\"{}\"); background-size: cover; background-position: center; background-attachment: fixed; }}\n",
            self.url
        );
        if self.moving {
            format!("@media (prefers-reduced-motion: no-preference) {{ {rule}}}\n")
        } else {
            rule
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_gif_plays_unless_less_motion_is_asked_for() {
        let look = |kind: &str| {
            json!({"veil": 60, "background": {
                "kind": "upload", "contentType": kind, "url": "/api/look/background/ada?v=2",
            }})
        };
        let gif = Backdrop::of(&look("image/gif")).unwrap();
        assert!(gif.sheet().ends_with("&veil=60&moving=1"));
        assert!(gif
            .css()
            .starts_with("@media (prefers-reduced-motion: no-preference) { :root"));
        let png = Backdrop::of(&look("image/png")).unwrap();
        assert!(png.sheet().ends_with("&veil=60"));
        assert!(png.css().starts_with(":root"));
    }
}
