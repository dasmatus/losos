//! What a server is and can do, as the apps ask before anything else.

use super::Release;
use serde_json::{json, Value};

/// A server under the name the apps show for it.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub struct Discovery<'a> {
    product: &'a str,
}

impl Discovery<'_> {
    /// The box's accent, from admin-ui/app/src/styles/tokens.css.
    const fn accent() -> &'static str {
        "#0e6e7d"
    }

    /// `/status.php`: a server is here, and which version it speaks.
    #[must_use]
    pub fn status(&self) -> Value {
        json!({
            "installed": true,
            "maintenance": false,
            "needsDbUpgrade": false,
            "version": Release::dotted(),
            "versionstring": Release::text(),
            "edition": "",
            "productname": self.product,
            "extendedSupport": false,
        })
    }

    /// What the server can do; the apps turn their features on and off by
    /// it.
    #[must_use]
    pub fn capabilities(&self) -> Value {
        let [major, minor, micro, _] = Release::numbers();
        json!({
            "version": {
                "major": major,
                "minor": minor,
                "micro": micro,
                "string": Release::text(),
                "edition": "",
                "extendedSupport": false,
            },
            "capabilities": {
                "core": {
                    "pollinterval": 60,
                    "webdav-root": "remote.php/webdav",
                    "reference-api": false,
                    "mod-rewrite-working": true,
                },
                "bruteforce": { "delay": 0, "allow-listed": false },
                "files": {
                    "bigfilechunking": true,
                    "blacklisted_files": [".htaccess"],
                    "forbidden_filename_characters": ["/", "\\"],
                    "undelete": true,
                    "versioning": true,
                    "version_labeling": false,
                    "version_deletion": false,
                    "favorites": true,
                },
                "dav": {
                    "chunking": "1.0",
                    "bulkupload": "",
                },
                "checksums": {
                    "supportedTypes": ["SHA1"],
                    "preferredUploadType": "SHA1",
                },
                "files_sharing": Self::sharing(),
                "theming": self.theming(),
                "user": { "expire_date": { "enabled": false } },
            }
        })
    }

    /// The `files_sharing` capability the apps read.
    #[must_use]
    pub fn sharing() -> Value {
        json!({ "api_enabled": false })
    }

    fn theming(&self) -> Value {
        let accent = Self::accent();
        json!({
            "name": self.product,
            "url": "",
            "slogan": "",
            "color": accent,
            "color-text": "#ffffff",
            "color-element": accent,
            "color-element-bright": accent,
            "color-element-dark": accent,
            "logo": "",
            "background": "",
            "background-plain": true,
            "background-default": true,
            "logoheader": "",
            "favicon": "",
        })
    }
}

#[cfg(test)]
mod tests;
